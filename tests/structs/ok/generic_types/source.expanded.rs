use harvestype::FieldTypes;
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
pub trait TractorWheelFields {
    type Inner;
    type Tire;
    type IsDamaged;
    type Size;
}
impl<I: Into<String>, SizeUnit, Tire> TractorWheelFields
for TractorWheel<I, SizeUnit, Tire>
where
    Tire: From<String>,
{
    type Inner = I;
    type Tire = Tire;
    type IsDamaged = bool;
    type Size = SizeUnit;
}
