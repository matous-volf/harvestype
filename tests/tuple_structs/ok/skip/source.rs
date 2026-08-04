use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[allow(dead_code)]
pub struct PoohLunch(#[harvestype(skip)] i8, String, #[harvestype(skip)] ());
