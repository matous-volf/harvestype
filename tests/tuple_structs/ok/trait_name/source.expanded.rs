use harvestype::FieldTypes;
#[harvestype(trait_name(TheBoyWhoLived))]
#[allow(dead_code)]
pub struct HarryPotter(String, char);
pub trait TheBoyWhoLived {
    type Field0;
    type Field1;
}
impl TheBoyWhoLived for HarryPotter {
    type Field0 = String;
    type Field1 = char;
}
