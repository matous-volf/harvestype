use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[allow(dead_code)]
pub struct FixedWords {
    #[harvestype(rename(BornEarly))]
    old: bool,
    okay: String,
    #[harvestype(rename(Borrow))]
    theft: u8,
}
