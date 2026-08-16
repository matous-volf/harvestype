use harvestype::FieldTypes;
#[harvestype(trait_name(Terry))]
#[allow(dead_code)]
pub enum Harry {
    AndMarv(bool),
    Unknown,
    Potter { wand: String, lightning_scar: char },
}
///A helper trait for exposing the types of `Harry`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub trait Terry {
    ///The type of the `AndMarv` variant's `0` field.
    type AndMarvField0;
    ///The type of the `Potter` variant's `wand` field.
    type PotterWand;
    ///The type of the `Potter` variant's `lightning_scar` field.
    type PotterLightningScar;
}
impl Terry for Harry {
    type AndMarvField0 = bool;
    type PotterWand = String;
    type PotterLightningScar = char;
}
