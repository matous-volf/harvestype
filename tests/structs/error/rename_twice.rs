use harvestype::FieldTypes;

#[derive(FieldTypes)]
struct Struct {
    #[harvestype(rename(Different))]
    #[harvestype(rename(TotallyDifferent))]
    field: String,
}
