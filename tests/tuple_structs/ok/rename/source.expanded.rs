use harvestype::FieldTypes;
#[allow(dead_code)]
pub struct FixedWords(
    #[harvestype(rename(BornEarly))]
    bool,
    String,
    #[harvestype(rename(Borrow))]
    u8,
);
///A helper trait for exposing the types of `FixedWords`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub trait FixedWordsFields {
    ///The type of the `0` field.
    type BornEarly;
    ///The type of the `1` field.
    type Field1;
    ///The type of the `2` field.
    type Borrow;
}
impl FixedWordsFields for FixedWords {
    type BornEarly = bool;
    type Field1 = String;
    type Borrow = u8;
}
