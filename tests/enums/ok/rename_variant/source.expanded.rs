use harvestype::FieldTypes;
#[allow(dead_code)]
pub enum FixedWords {
    #[harvestype(rename(Titled))]
    Named { old: bool, okay: String, theft: u8 },
    Same(u16),
    Unchanged { old: bool, okay: u8 },
    #[harvestype(rename(Untitled))]
    Unnamed(u16),
    None,
    #[harvestype(rename(NeverSeen))]
    Nonexistent,
}
///A helper trait for exposing the types of `FixedWords`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub trait FixedWordsFields {
    ///The type of the `Titled` variant's `old` field.
    type TitledOld;
    ///The type of the `Titled` variant's `okay` field.
    type TitledOkay;
    ///The type of the `Titled` variant's `theft` field.
    type TitledTheft;
    ///The type of the `Same` variant's `0` field.
    type SameField0;
    ///The type of the `Unchanged` variant's `old` field.
    type UnchangedOld;
    ///The type of the `Unchanged` variant's `okay` field.
    type UnchangedOkay;
    ///The type of the `Untitled` variant's `0` field.
    type UntitledField0;
}
impl FixedWordsFields for FixedWords {
    type TitledOld = bool;
    type TitledOkay = String;
    type TitledTheft = u8;
    type SameField0 = u16;
    type UnchangedOld = bool;
    type UnchangedOkay = u8;
    type UntitledField0 = u16;
}
