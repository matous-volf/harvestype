use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[allow(dead_code)]
pub enum TheNeverhoodCharacters<const CLAY_VOLUME: usize, const HOBORG_AGE: i16> {
    Willie,
    Klaymen {
        clay: [bool; CLAY_VOLUME],
        mind: i128,
    },
    Hoborg(i16),
}
