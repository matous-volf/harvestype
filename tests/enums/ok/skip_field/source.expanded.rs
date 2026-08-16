use harvestype::FieldTypes;
#[allow(dead_code)]
pub enum FixedWords {
    Named { #[harvestype(skip)] old: bool, okay: String, #[harvestype(skip)] theft: u8 },
    Unnamed(#[harvestype(skip)] u16, u16, #[harvestype(skip)] String),
    Nonexistent,
}
///A helper trait for exposing the types of `FixedWords`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub trait FixedWordsFields {
    ///The type of the `Named` variant's `okay` field.
    type NamedOkay;
    ///The type of the `Unnamed` variant's `1` field.
    type UnnamedField1;
}
impl FixedWordsFields for FixedWords {
    type NamedOkay = String;
    type UnnamedField1 = u16;
}
