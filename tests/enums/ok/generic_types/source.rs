use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[allow(dead_code)]
pub enum TractorWheel<I: Into<String>, SizeUnit, Tire>
where
    Tire: From<String>,
{
    Small {
        inner: I,
        is_damaged: i8,
        screws: usize,
        rubber: Tire,
    },
    Large {
        inner: I,
        tire: Tire,
        is_damaged: bool,
        size: SizeUnit,
    },
    Medium,
}
