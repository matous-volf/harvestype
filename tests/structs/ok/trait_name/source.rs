use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[harvestype(trait_name(TheBoyWhoLived))]
#[allow(dead_code)]
pub struct HarryPotter {
    wand: String,
    lightning_scar: char,
}
