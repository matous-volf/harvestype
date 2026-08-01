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
pub trait FixedWordsFields {
    type TitledOld;
    type TitledOkay;
    type TitledTheft;
    type SameField0;
    type UnchangedOld;
    type UnchangedOkay;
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
