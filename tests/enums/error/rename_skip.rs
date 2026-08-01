use harvestype::FieldTypes;

#[derive(FieldTypes)]
struct Struct {
    #[harvestype(rename(Different))]
    #[harvestype(skip)]
    field: String,
}
