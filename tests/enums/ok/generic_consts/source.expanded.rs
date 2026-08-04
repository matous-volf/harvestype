use harvestype::FieldTypes;
#[allow(dead_code)]
pub enum TheNeverhoodCharacters<const CLAY_VOLUME: usize, const HOBORG_AGE: i16> {
    Willie,
    Klaymen { clay: [bool; CLAY_VOLUME], mind: i128 },
    Hoborg(i16),
}
pub trait TheNeverhoodCharactersFields {
    type KlaymenClay;
    type KlaymenMind;
    type HoborgField0;
}
impl<const CLAY_VOLUME: usize, const HOBORG_AGE: i16> TheNeverhoodCharactersFields
for TheNeverhoodCharacters<CLAY_VOLUME, HOBORG_AGE> {
    type KlaymenClay = [bool; CLAY_VOLUME];
    type KlaymenMind = i128;
    type HoborgField0 = i16;
}
