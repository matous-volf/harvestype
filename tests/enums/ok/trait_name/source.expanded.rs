use harvestype::FieldTypes;
#[harvestype(trait_name(Terry))]
#[allow(dead_code)]
pub enum Harry {
    AndMarv(bool),
    Unknown,
    Potter { wand: String, lightning_scar: char },
}
pub trait Terry {
    type AndMarvField0;
    type PotterWand;
    type PotterLightningScar;
}
impl Terry for Harry {
    type AndMarvField0 = bool;
    type PotterWand = String;
    type PotterLightningScar = char;
}
