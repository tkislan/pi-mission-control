use base64::prelude::{BASE64_URL_SAFE_NO_PAD, Engine};

use super::*;

#[test]
fn hides_the_key_in_its_debug_output() {
    let secret = "0123456789abcdef0123456789abcdef";

    let output = format!("{:?}", SigningKey::new(secret).unwrap());

    assert!(!output.contains(secret), "got {output}");
    let bytes = format!("{:?}", secret.as_bytes());
    assert!(!output.contains(&bytes), "got {output}");
}

#[test]
fn signs_as_other_implementations_of_hs256_do() {
    // The example in RFC 7515, appendix A.1.
    let key = BASE64_URL_SAFE_NO_PAD
        .decode("AyM1SysPpbyDfgZld3umj1qzKObwVMkoqQ-EstJQLr_T-1qS0gZH75aKtMN3Yj0iPS4hcgUuTwjAzZr1Z9CAow")
        .unwrap();
    let message = "eyJ0eXAiOiJKV1QiLA0KICJhbGciOiJIUzI1NiJ9.\
                   eyJpc3MiOiJqb2UiLA0KICJleHAiOjEzMDA4MTkzODAsDQogImh0dHA6Ly9leGFtcGxlLmNvbS9pc19yb290Ijp0cnVlfQ";

    let signature = Hs256::new(Algorithm::HS256, &key)
        .unwrap()
        .sign(message.as_bytes());

    assert_eq!(
        BASE64_URL_SAFE_NO_PAD.encode(signature),
        "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"
    );
}
