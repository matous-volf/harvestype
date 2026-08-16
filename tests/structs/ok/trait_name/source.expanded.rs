use harvestype::FieldTypes;
#[harvestype(trait_name(TheBoyWhoLived))]
#[allow(dead_code)]
pub struct HarryPotter {
    wand: String,
    lightning_scar: char,
}
///A helper trait for exposing the types of `HarryPotter`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub trait TheBoyWhoLived {
    ///The type of the `wand` field.
    type Wand;
    ///The type of the `lightning_scar` field.
    type LightningScar;
}
impl TheBoyWhoLived for HarryPotter {
    type Wand = String;
    type LightningScar = char;
}
