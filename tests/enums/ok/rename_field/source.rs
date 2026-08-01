use harvestype::FieldTypes;

#[derive(FieldTypes)]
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
        #[harvestype(rename(First))] u16,
        u16,
        #[harvestype(rename(LastNotLeast))] String,
    ),
    Nonexistent,
}
