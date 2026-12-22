// @generated automatically by Diesel CLI.

diesel::table! {
    api_keys (id) {
        id -> Uuid,
        user_id -> Uuid,
        key -> Text,
    }
}

diesel::table! {
    hosts (id) {
        id -> Uuid,
        user_id -> Uuid,
        name -> Text,
        hostname -> Text,
    }
}

diesel::table! {
    users (id) {
        id -> Uuid,
        username -> Text,
        password_hash -> Text,
    }
}

diesel::joinable!(api_keys -> users (user_id));
diesel::joinable!(hosts -> users (user_id));

diesel::allow_tables_to_appear_in_same_query!(api_keys, hosts, users,);
