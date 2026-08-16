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
///A helper trait for exposing the types of `TractorWheel`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub trait TractorWheelFields {
    ///The type of the `0` field.
    type Field0;
    ///The type of the `1` field.
    type Field1;
    ///The type of the `2` field.
    type Field2;
    ///The type of the `3` field.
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
