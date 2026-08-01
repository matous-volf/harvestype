use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[allow(dead_code)]
pub enum FixedWords {
    #[harvestype(rename(Titled))]
    Named {
        old: bool,
        okay: String,
        theft: u8,
    },
    Same(u16),
    Unchanged {
        old: bool,
        okay: u8,
    },
    #[harvestype(rename(Untitled))]
    Unnamed(u16),
    None,
    #[harvestype(rename(NeverSeen))]
    Nonexistent,
}
