use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[allow(dead_code)]
pub enum FixedWords {
    Named {
        #[harvestype(skip)]
        old: bool,
        okay: String,
        #[harvestype(skip)]
        theft: u8,
    },
    Unnamed(#[harvestype(skip)] u16, u16, #[harvestype(skip)] String),
    Nonexistent,
}
