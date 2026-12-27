use hmac::{Hmac, KeyInit, Mac};
use jsonwebtoken::crypto::{CryptoProvider, JwtSigner, JwtVerifier, KeyUtils};
use jsonwebtoken::errors::{ErrorKind, new_error};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use signature::{Signer, Verifier};
use uuid::Uuid;

use crate::error::Error;

const MINIMUM_KEY_BYTES: usize = 32;

const DAY: u64 = 24 * 60 * 60;
const IDLE_LIMIT: u64 = 7 * DAY;
const RENEWAL_AGE: u64 = DAY;
const SIGN_IN_LIMIT: u64 = 180 * DAY;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Claims {
    #[serde(rename = "sub")]
    pub user_id: Uuid,
    pub username: String,
    #[serde(rename = "sid")]
    pub sign_in_id: Uuid,
    #[serde(rename = "auth_time")]
    pub password_entered_at: u64,
    #[serde(rename = "iat")]
    pub issued_at: u64,
    #[serde(rename = "exp")]
    pub expires_at: u64,
}

impl Claims {
    pub fn new(user_id: Uuid, username: String, now: u64) -> Result<Claims, Error> {
        let mut random = [0; 16];
        getrandom::fill(&mut random)?;

        Ok(Claims {
            user_id,
            username,
            sign_in_id: uuid::Builder::from_random_bytes(random).into_uuid(),
            password_entered_at: now,
            issued_at: now,
            expires_at: now + IDLE_LIMIT,
        })
    }

    pub fn renewed(&self, now: u64) -> Option<Claims> {
        (now > self.issued_at + RENEWAL_AGE).then(|| Claims {
            issued_at: now,
            expires_at: (now + IDLE_LIMIT).min(self.password_entered_at + SIGN_IN_LIMIT),
            ..self.clone()
        })
    }
}

#[derive(Clone, Debug)]
pub struct SigningKey {
    encoding: EncodingKey,
    decoding: DecodingKey,
}

impl SigningKey {
    pub fn new(secret: &str) -> Result<SigningKey, Error> {
        if secret.len() < MINIMUM_KEY_BYTES {
            return Err(Error::SigningKeyTooShort {
                minimum: MINIMUM_KEY_BYTES,
            });
        }
        // This fails only when an earlier key has installed the same provider.
        let _ = HS256_PROVIDER.install_default();

        let secret = secret.as_bytes();
        Ok(SigningKey {
            encoding: EncodingKey::from_secret(secret).expect("the key isn't empty"),
            decoding: DecodingKey::from_secret(secret).expect("the key isn't empty"),
        })
    }

    pub fn sign(&self, claims: &Claims) -> String {
        jsonwebtoken::encode(&Header::new(Algorithm::HS256), claims, &self.encoding)
            .expect("claims are always valid JSON")
    }

    pub fn verify(&self, token: &str) -> Result<Claims, Error> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.leeway = 0;

        match jsonwebtoken::decode(token, &self.decoding, &validation) {
            Ok(token) => Ok(token.claims),
            Err(_) => Err(Error::InvalidToken),
        }
    }
}

static HS256_PROVIDER: CryptoProvider = CryptoProvider {
    signer_factory: |algorithm, key| Ok(Box::new(Hs256::new(*algorithm, key.as_bytes())?)),
    verifier_factory: |algorithm, key| {
        Ok(Box::new(Hs256::new(*algorithm, key.try_get_as_bytes()?)?))
    },
    key_utils: KeyUtils::new_unimplemented(),
};

struct Hs256(Hmac<Sha256>);

impl Hs256 {
    fn new(algorithm: Algorithm, key: &[u8]) -> jsonwebtoken::errors::Result<Hs256> {
        if algorithm != Algorithm::HS256 {
            return Err(new_error(ErrorKind::UnsupportedAlgorithm));
        }
        let hmac = Hmac::new_from_slice(key).expect("HMAC takes a key of any length");
        Ok(Hs256(hmac))
    }
}

impl Signer<Vec<u8>> for Hs256 {
    fn try_sign(&self, msg: &[u8]) -> Result<Vec<u8>, signature::Error> {
        let hmac = self.0.clone().chain_update(msg);
        Ok(hmac.finalize().into_bytes().to_vec())
    }
}

impl JwtSigner for Hs256 {
    fn algorithm(&self) -> Algorithm {
        Algorithm::HS256
    }
}

impl Verifier<Vec<u8>> for Hs256 {
    fn verify(&self, msg: &[u8], signature: &Vec<u8>) -> Result<(), signature::Error> {
        let hmac = self.0.clone().chain_update(msg);
        hmac.verify_slice(signature)
            .map_err(signature::Error::from_source)
    }
}

impl JwtVerifier for Hs256 {
    fn algorithm(&self) -> Algorithm {
        Algorithm::HS256
    }
}

#[cfg(test)]
#[path = "token_tests.rs"]
mod tests;
