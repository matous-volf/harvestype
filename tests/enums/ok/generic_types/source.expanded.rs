use harvestype::FieldTypes;
#[allow(dead_code)]
pub enum TractorWheel<I: Into<String>, SizeUnit, Tire>
where
    Tire: From<String>,
{
    Small { inner: I, is_damaged: i8, screws: usize, rubber: Tire },
    Large { inner: I, tire: Tire, is_damaged: bool, size: SizeUnit },
    Medium,
}
///A helper trait for exposing the types of `TractorWheel`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub trait TractorWheelFields {
    ///The type of the `Small` variant's `inner` field.
    type SmallInner;
    ///The type of the `Small` variant's `is_damaged` field.
    type SmallIsDamaged;
    ///The type of the `Small` variant's `screws` field.
    type SmallScrews;
    ///The type of the `Small` variant's `rubber` field.
    type SmallRubber;
    ///The type of the `Large` variant's `inner` field.
    type LargeInner;
    ///The type of the `Large` variant's `tire` field.
    type LargeTire;
    ///The type of the `Large` variant's `is_damaged` field.
    type LargeIsDamaged;
    ///The type of the `Large` variant's `size` field.
    type LargeSize;
}
impl<I: Into<String>, SizeUnit, Tire> TractorWheelFields
for TractorWheel<I, SizeUnit, Tire>
where
    Tire: From<String>,
{
    type SmallInner = I;
    type SmallIsDamaged = i8;
    type SmallScrews = usize;
    type SmallRubber = Tire;
    type LargeInner = I;
    type LargeTire = Tire;
    type LargeIsDamaged = bool;
    type LargeSize = SizeUnit;
}
