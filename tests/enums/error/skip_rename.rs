use harvestype::FieldTypes;

#[derive(FieldTypes)]
struct Struct {
    #[harvestype(skip)]
    #[harvestype(rename(Different))]
    field: String,
}
