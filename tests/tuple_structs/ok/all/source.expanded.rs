use harvestype::FieldTypes;
#[harvestype(trait_name(HarvestedFields), trait_visibility(pub(super)))]
#[allow(dead_code)]
pub struct Videogame<
    'title,
    'dev,
    T,
    const IS_PLATFORMER: bool,
    Developer: for<'s> From<&'s str>,
    const PLAYER_COUNT: usize,
>(
    &'title str,
    u16,
    &'dev Developer,
    u32,
    #[harvestype(skip)]
    T,
    #[harvestype(rename(ThemeColor))]
    String,
    [bool; PLAYER_COUNT],
)
where
    T: PartialEq<Developer>;
pub(super) trait HarvestedFields {
    type Field0;
    type Field1;
    type Field2;
    type Field3;
    type ThemeColor;
    type Field6;
}
impl<
    'title,
    'dev,
    T,
    const IS_PLATFORMER: bool,
    Developer: for<'s> From<&'s str>,
    const PLAYER_COUNT: usize,
> HarvestedFields for Videogame<'title, 'dev, T, IS_PLATFORMER, Developer, PLAYER_COUNT>
where
    T: PartialEq<Developer>,
{
    type Field0 = &'title str;
    type Field1 = u16;
    type Field2 = &'dev Developer;
    type Field3 = u32;
    type ThemeColor = String;
    type Field6 = [bool; PLAYER_COUNT];
}
