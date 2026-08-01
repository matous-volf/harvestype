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
pub trait FixedWordsFields {
    type SameField0;
    type UnchangedOld;
    type UnchangedOkay;
}
impl FixedWordsFields for FixedWords {
    type SameField0 = u16;
    type UnchangedOld = bool;
    type UnchangedOkay = u8;
}
