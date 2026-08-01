use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[trait_name(Variants)]
#[trait_visibility(pub)]
enum Options {
    First {
        field_1: String,
        field_2: String,
    },
    Second(String, String),
    Third,
}
