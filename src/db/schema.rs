// @generated automatically by Diesel CLI.

diesel::table! {
    bookmarks (id) {
        id -> Integer,
        alias -> Text,
        path -> Text,
        access_count -> Integer,
        created_at -> BigInt,
        updated_at -> BigInt,
    }
}
