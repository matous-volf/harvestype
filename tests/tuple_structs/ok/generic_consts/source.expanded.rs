use harvestype::FieldTypes;
#[allow(dead_code)]
pub struct TheNeverhood<const CLAY_VOLUME: usize, const HOBORG_AGE: i16>(
    [bool; CLAY_VOLUME],
    String,
    i128,
);
///A helper trait for exposing the types of `TheNeverhood`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub trait TheNeverhoodFields {
    ///The type of the `0` field.
    type Field0;
    ///The type of the `1` field.
    type Field1;
    ///The type of the `2` field.
    type Field2;
}
impl<const CLAY_VOLUME: usize, const HOBORG_AGE: i16> TheNeverhoodFields
for TheNeverhood<CLAY_VOLUME, HOBORG_AGE> {
    type Field0 = [bool; CLAY_VOLUME];
    type Field1 = String;
    type Field2 = i128;
}
