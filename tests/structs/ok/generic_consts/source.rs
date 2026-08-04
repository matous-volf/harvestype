use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[allow(dead_code)]
pub struct TheNeverhood<const CLAY_VOLUME: usize, const HOBORG_AGE: i16> {
    clay: [bool; CLAY_VOLUME],
    willie: String,
    hoborg_age: i128,
}
