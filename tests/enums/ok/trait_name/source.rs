use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[harvestype(trait_name(Terry))]
#[allow(dead_code)]
pub enum Harry {
    AndMarv(bool),
    Unknown,
    Potter { wand: String, lightning_scar: char },
}
