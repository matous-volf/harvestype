use harvestype::FieldTypes;
#[allow(dead_code)]
pub struct PoohLunch(#[harvestype(skip)] i8, String, #[harvestype(skip)] ());
///A helper trait for exposing the types of `PoohLunch`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub trait PoohLunchFields {
    ///The type of the `1` field.
    type Field1;
}
impl PoohLunchFields for PoohLunch {
    type Field1 = String;
}
