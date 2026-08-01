use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[allow(dead_code)]
pub struct TractorWheel<I: Into<String>, SizeUnit, Tire>
where
    Tire: From<String>,
{
    inner: I,
    tire: Tire,
    is_damaged: bool,
    size: SizeUnit,
}
