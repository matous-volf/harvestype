use harvestype::FieldTypes;

#[derive(FieldTypes)]
struct Struct(#[harvestype(nonexistent)] String);
