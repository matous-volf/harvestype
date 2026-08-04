use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[trait_name(Variants)]
#[trait_visibility(pub)]
struct Options {
    field_1: String,
    field_2: String,
}
