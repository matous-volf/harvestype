use harvestype::FieldTypes;

#[derive(FieldTypes)]
struct Options {
    #[rename(Field0)]
    field_1: String,
    #[skip]
    field_2: String,
}
