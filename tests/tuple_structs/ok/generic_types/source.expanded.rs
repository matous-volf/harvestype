use harvestype::FieldTypes;
#[allow(dead_code)]
pub struct TractorWheel<I: Into<String>, SizeUnit, Tire>(
    I,
    Tire,
    bool,
    SizeUnit,
)
where
    Tire: From<String>;
pub trait TractorWheelFields {
    type Field0;
    type Field1;
    type Field2;
    type Field3;
}
impl<I: Into<String>, SizeUnit, Tire> TractorWheelFields
for TractorWheel<I, SizeUnit, Tire>
where
    Tire: From<String>,
{
    type Field0 = I;
    type Field1 = Tire;
    type Field2 = bool;
    type Field3 = SizeUnit;
}
