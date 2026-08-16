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
>
where
    T: PartialEq<Developer>,
{
    title: &'title str,
    release_year: u16,
    developer: &'dev Developer,
    level_count: u32,
    #[harvestype(skip)]
    secret_key: T,
    #[harvestype(rename(ThemeColor))]
    theme_colour: String,
    players: [bool; PLAYER_COUNT],
}
///A helper trait for exposing the types of `Videogame`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub(super) trait HarvestedFields {
    ///The type of the `title` field.
    type Title;
    ///The type of the `release_year` field.
    type ReleaseYear;
    ///The type of the `developer` field.
    type Developer;
    ///The type of the `level_count` field.
    type LevelCount;
    ///The type of the `theme_colour` field.
    type ThemeColor;
    ///The type of the `players` field.
    type Players;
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
    type Title = &'title str;
    type ReleaseYear = u16;
    type Developer = &'dev Developer;
    type LevelCount = u32;
    type ThemeColor = String;
    type Players = [bool; PLAYER_COUNT];
}
