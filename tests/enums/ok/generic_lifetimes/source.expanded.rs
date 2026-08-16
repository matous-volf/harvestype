use harvestype::FieldTypes;
#[allow(dead_code)]
pub enum CombineHarvester<'crop, 'header_width> {
    Ready {
        crop: &'crop str,
        capacity_litres: u32,
        header_width_meters: &'header_width f32,
    },
    None,
    Broken(String, &'header_width str),
}
///A helper trait for exposing the types of `CombineHarvester`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub trait CombineHarvesterFields {
    ///The type of the `Ready` variant's `crop` field.
    type ReadyCrop;
    ///The type of the `Ready` variant's `capacity_litres` field.
    type ReadyCapacityLitres;
    ///The type of the `Ready` variant's `header_width_meters` field.
    type ReadyHeaderWidthMeters;
    ///The type of the `Broken` variant's `0` field.
    type BrokenField0;
    ///The type of the `Broken` variant's `1` field.
    type BrokenField1;
}
impl<'crop, 'header_width> CombineHarvesterFields
for CombineHarvester<'crop, 'header_width> {
    type ReadyCrop = &'crop str;
    type ReadyCapacityLitres = u32;
    type ReadyHeaderWidthMeters = &'header_width f32;
    type BrokenField0 = String;
    type BrokenField1 = &'header_width str;
}
