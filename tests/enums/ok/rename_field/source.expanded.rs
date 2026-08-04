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
pub trait FixedWordsFields {
    type NamedBornEarly;
    type NamedOkay;
    type NamedBorrow;
    type UnnamedFirst;
    type UnnamedField1;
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
