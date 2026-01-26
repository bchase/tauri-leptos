// @generated automatically by Diesel CLI.

diesel::table! {
    people (id) {
        id -> Nullable<Integer>,
        name -> Text,
    }
}
