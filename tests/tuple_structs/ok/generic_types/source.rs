use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[allow(dead_code)]
pub struct TractorWheel<I: Into<String>, SizeUnit, Tire>(I, Tire, bool, SizeUnit)
where
    Tire: From<String>;
