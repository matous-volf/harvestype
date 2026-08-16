use harvestype::FieldTypes;
#[allow(dead_code)]
pub enum FixedWords {
    Named {
        #[harvestype(rename(BornEarly))]
        old: bool,
        okay: String,
        #[harvestype(rename(Borrow))]
        theft: u8,
    },
    Unnamed(
        #[harvestype(rename(First))]
        u16,
        u16,
        #[harvestype(rename(LastNotLeast))]
        String,
    ),
    Nonexistent,
}
///A helper trait for exposing the types of `FixedWords`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub trait FixedWordsFields {
    ///The type of the `Named` variant's `old` field.
    type NamedBornEarly;
    ///The type of the `Named` variant's `okay` field.
    type NamedOkay;
    ///The type of the `Named` variant's `theft` field.
    type NamedBorrow;
    ///The type of the `Unnamed` variant's `0` field.
    type UnnamedFirst;
    ///The type of the `Unnamed` variant's `1` field.
    type UnnamedField1;
    ///The type of the `Unnamed` variant's `2` field.
    type UnnamedLastNotLeast;
}
impl FixedWordsFields for FixedWords {
    type NamedBornEarly = bool;
    type NamedOkay = String;
    type NamedBorrow = u8;
    type UnnamedFirst = u16;
    type UnnamedField1 = u16;
    type UnnamedLastNotLeast = String;
}
