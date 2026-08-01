use harvestype::FieldTypes;
#[harvestype(trait_name(TheBoyWhoLived))]
#[allow(dead_code)]
pub struct HarryPotter {
    wand: String,
    lightning_scar: char,
}
pub trait TheBoyWhoLived {
    type Wand;
    type LightningScar;
}
impl TheBoyWhoLived for HarryPotter {
    type Wand = String;
    type LightningScar = char;
}
