use harvestype::FieldTypes;
#[harvestype(trait_name(TheBoyWhoLived))]
#[allow(dead_code)]
pub struct HarryPotter(String, char);
///A helper trait for exposing the types of `HarryPotter`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub trait TheBoyWhoLived {
    ///The type of the `0` field.
    type Field0;
    ///The type of the `1` field.
    type Field1;
}
impl TheBoyWhoLived for HarryPotter {
    type Field0 = String;
    type Field1 = char;
}
