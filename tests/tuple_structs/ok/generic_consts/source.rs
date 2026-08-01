use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[allow(dead_code)]
pub struct TheNeverhood<const CLAY_VOLUME: usize, const HOBORG_AGE: i16>(
    [bool; CLAY_VOLUME],
    String,
    i128,
);
