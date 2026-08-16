use harvestype::FieldTypes;
#[allow(dead_code)]
pub enum TheNeverhoodCharacters<const CLAY_VOLUME: usize, const HOBORG_AGE: i16> {
    Willie,
    Klaymen { clay: [bool; CLAY_VOLUME], mind: i128 },
    Hoborg(i16),
}
///A helper trait for exposing the types of `TheNeverhoodCharacters`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub trait TheNeverhoodCharactersFields {
    ///The type of the `Klaymen` variant's `clay` field.
    type KlaymenClay;
    ///The type of the `Klaymen` variant's `mind` field.
    type KlaymenMind;
    ///The type of the `Hoborg` variant's `0` field.
    type HoborgField0;
}
impl<const CLAY_VOLUME: usize, const HOBORG_AGE: i16> TheNeverhoodCharactersFields
for TheNeverhoodCharacters<CLAY_VOLUME, HOBORG_AGE> {
    type KlaymenClay = [bool; CLAY_VOLUME];
    type KlaymenMind = i128;
    type HoborgField0 = i16;
}
