use harvestype::FieldTypes;
#[allow(dead_code)]
pub enum FixedWords {
    #[harvestype(skip)]
    Named { old: bool, okay: String, theft: u8 },
    Same(u16),
    Unchanged { old: bool, okay: u8 },
    #[harvestype(skip)]
    Unnamed(u16),
    None,
    #[harvestype(skip)]
    Nonexistent,
}
///A helper trait for exposing the types of `FixedWords`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub trait FixedWordsFields {
    ///The type of the `Same` variant's `0` field.
    type SameField0;
    ///The type of the `Unchanged` variant's `old` field.
    type UnchangedOld;
    ///The type of the `Unchanged` variant's `okay` field.
    type UnchangedOkay;
}
impl FixedWordsFields for FixedWords {
    type SameField0 = u16;
    type UnchangedOld = bool;
    type UnchangedOkay = u8;
}
