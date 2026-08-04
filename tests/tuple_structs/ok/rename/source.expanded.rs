use harvestype::FieldTypes;
#[allow(dead_code)]
pub struct FixedWords(
    #[harvestype(rename(BornEarly))]
    bool,
    String,
    #[harvestype(rename(Borrow))]
    u8,
);
pub trait FixedWordsFields {
    type BornEarly;
    type Field1;
    type Borrow;
}
impl FixedWordsFields for FixedWords {
    type BornEarly = bool;
    type Field1 = String;
    type Borrow = u8;
}
