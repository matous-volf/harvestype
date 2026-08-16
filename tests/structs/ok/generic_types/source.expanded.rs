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
///A helper trait for exposing the types of `TractorWheel`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub trait TractorWheelFields {
    ///The type of the `inner` field.
    type Inner;
    ///The type of the `tire` field.
    type Tire;
    ///The type of the `is_damaged` field.
    type IsDamaged;
    ///The type of the `size` field.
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
