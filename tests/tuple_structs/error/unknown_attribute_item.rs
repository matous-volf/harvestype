use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[harvestype(nonexistent)]
struct Struct(String);
