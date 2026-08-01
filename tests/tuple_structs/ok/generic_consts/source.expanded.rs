use harvestype::FieldTypes;
#[allow(dead_code)]
pub struct TheNeverhood<const CLAY_VOLUME: usize, const HOBORG_AGE: i16>(
    [bool; CLAY_VOLUME],
    String,
    i128,
);
pub trait TheNeverhoodFields {
    type Field0;
    type Field1;
    type Field2;
}
impl<const CLAY_VOLUME: usize, const HOBORG_AGE: i16> TheNeverhoodFields
for TheNeverhood<CLAY_VOLUME, HOBORG_AGE> {
    type Field0 = [bool; CLAY_VOLUME];
    type Field1 = String;
    type Field2 = i128;
}
