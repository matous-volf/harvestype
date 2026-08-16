use harvestype::FieldTypes;
#[allow(dead_code)]
pub struct PoohLunch {
    #[harvestype(skip)]
    bread: i8,
    honey: String,
    #[harvestype(skip)]
    carrot: (),
}
///A helper trait for exposing the types of `PoohLunch`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub trait PoohLunchFields {
    ///The type of the `honey` field.
    type Honey;
}
impl PoohLunchFields for PoohLunch {
    type Honey = String;
}
