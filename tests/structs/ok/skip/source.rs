use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[allow(dead_code)]
pub struct PoohLunch {
    #[harvestype(skip)]
    bread: i8,
    honey: String,
    #[harvestype(skip)]
    carrot: (),
}
