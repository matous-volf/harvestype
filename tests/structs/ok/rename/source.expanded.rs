use harvestype::FieldTypes;
#[allow(dead_code)]
pub struct FixedWords {
    #[harvestype(rename(BornEarly))]
    old: bool,
    okay: String,
    #[harvestype(rename(Borrow))]
    theft: u8,
}
///A helper trait for exposing the types of `FixedWords`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub trait FixedWordsFields {
    ///The type of the `old` field.
    type BornEarly;
    ///The type of the `okay` field.
    type Okay;
    ///The type of the `theft` field.
    type Borrow;
}
impl FixedWordsFields for FixedWords {
    type BornEarly = bool;
    type Okay = String;
    type Borrow = u8;
}
