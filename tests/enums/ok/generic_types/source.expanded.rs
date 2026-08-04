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
pub trait TractorWheelFields {
    type SmallInner;
    type SmallIsDamaged;
    type SmallScrews;
    type SmallRubber;
    type LargeInner;
    type LargeTire;
    type LargeIsDamaged;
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
