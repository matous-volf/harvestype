use harvestype::FieldTypes;

#[derive(FieldTypes)]
struct Options(#[rename(Field0)] String, #[skip] String);
