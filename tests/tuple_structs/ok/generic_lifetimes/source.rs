use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[allow(dead_code)]
pub struct CombineHarvester<'crop, 'header_width>(&'crop str, u32, &'header_width f32);
