use harvestype::FieldTypes;
#[allow(dead_code)]
pub struct FixedWords {
    #[harvestype(rename(BornEarly))]
    old: bool,
    okay: String,
    #[harvestype(rename(Borrow))]
    theft: u8,
}
pub trait FixedWordsFields {
    type BornEarly;
    type Okay;
    type Borrow;
}
impl FixedWordsFields for FixedWords {
    type BornEarly = bool;
    type Okay = String;
    type Borrow = u8;
}
