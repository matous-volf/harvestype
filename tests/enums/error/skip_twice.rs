use harvestype::FieldTypes;

#[derive(FieldTypes)]
struct Struct {
    #[harvestype(skip)]
    #[harvestype(skip)]
    field: String,
}
