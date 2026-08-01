use harvestype::FieldTypes;
#[allow(dead_code)]
pub struct PoohLunch(#[harvestype(skip)] i8, String, #[harvestype(skip)] ());
pub trait PoohLunchFields {
    type Field1;
}
impl PoohLunchFields for PoohLunch {
    type Field1 = String;
}
