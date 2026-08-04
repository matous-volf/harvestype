use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[harvestype(trait_name(TheBoyWhoLived))]
#[allow(dead_code)]
pub struct HarryPotter(String, char);
