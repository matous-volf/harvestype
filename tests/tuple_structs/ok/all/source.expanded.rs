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
///A helper trait for exposing the types of `Videogame`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub(super) trait HarvestedFields {
    ///The type of the `0` field.
    type Field0;
    ///The type of the `1` field.
    type Field1;
    ///The type of the `2` field.
    type Field2;
    ///The type of the `3` field.
    type Field3;
    ///The type of the `5` field.
    type ThemeColor;
    ///The type of the `6` field.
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
