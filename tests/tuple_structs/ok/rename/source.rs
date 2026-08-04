use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[allow(dead_code)]
pub struct FixedWords(
    #[harvestype(rename(BornEarly))] bool,
    String,
    #[harvestype(rename(Borrow))] u8,
);
