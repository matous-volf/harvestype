use harvestype::FieldTypes;
#[allow(dead_code)]
pub struct TheNeverhood<const CLAY_VOLUME: usize, const HOBORG_AGE: i16> {
    clay: [bool; CLAY_VOLUME],
    willie: String,
    hoborg_age: i128,
}
///A helper trait for exposing the types of `TheNeverhood`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub trait TheNeverhoodFields {
    ///The type of the `clay` field.
    type Clay;
    ///The type of the `willie` field.
    type Willie;
    ///The type of the `hoborg_age` field.
    type HoborgAge;
}
impl<const CLAY_VOLUME: usize, const HOBORG_AGE: i16> TheNeverhoodFields
for TheNeverhood<CLAY_VOLUME, HOBORG_AGE> {
    type Clay = [bool; CLAY_VOLUME];
    type Willie = String;
    type HoborgAge = i128;
}
