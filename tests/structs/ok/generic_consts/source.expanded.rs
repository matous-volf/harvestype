use harvestype::FieldTypes;
#[allow(dead_code)]
pub struct TheNeverhood<const CLAY_VOLUME: usize, const HOBORG_AGE: i16> {
    clay: [bool; CLAY_VOLUME],
    willie: String,
    hoborg_age: i128,
}
pub trait TheNeverhoodFields {
    type Clay;
    type Willie;
    type HoborgAge;
}
impl<const CLAY_VOLUME: usize, const HOBORG_AGE: i16> TheNeverhoodFields
for TheNeverhood<CLAY_VOLUME, HOBORG_AGE> {
    type Clay = [bool; CLAY_VOLUME];
    type Willie = String;
    type HoborgAge = i128;
}
