use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[trait_name(Variants)]
#[trait_visibility(pub)]
struct Options(String, String);
