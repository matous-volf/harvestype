use harvestype::FieldTypes;
#[allow(dead_code)]
pub struct PoohLunch {
    #[harvestype(skip)]
    bread: i8,
    honey: String,
    #[harvestype(skip)]
    carrot: (),
}
pub trait PoohLunchFields {
    type Honey;
}
impl PoohLunchFields for PoohLunch {
    type Honey = String;
}
