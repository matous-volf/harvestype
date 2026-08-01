use harvestype::FieldTypes;

#[derive(FieldTypes)]
enum Options {
    First {
        #[rename(Field0)]
        field_1: String,
        #[skip]
        field_2: String,
    },
    Second(#[rename(Field0)] String, #[skip] String),
    Third,
}
