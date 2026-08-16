use harvestype::FieldTypes;
#[harvestype(trait_name(HarvestedFields), trait_visibility(pub(super)))]
#[allow(dead_code)]
pub enum Videogame<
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
    #[harvestype(rename(BachAVrah))]
    AlexAndDerMurder {
        title: &'title str,
        release_year: u16,
        developer: &'dev Developer,
        level_count: u32,
        #[harvestype(skip)]
        secret_key: T,
        #[harvestype(rename(ThemeColor))]
        theme_colour: String,
        players: [bool; PLAYER_COUNT],
    },
    #[harvestype(skip)]
    FarmingSimulator(
        #[harvestype(skip)]
        String,
        #[harvestype(rename(CoinCount))]
        i32,
        bool,
    ),
    KingdomTwoCrowns(
        #[harvestype(skip)]
        String,
        #[harvestype(rename(CoinCount))]
        i32,
        bool,
    ),
    #[harvestype(skip)]
    KingdomRush { enemies: [String; 4], controls: u8 },
    GiantsAndDwarves,
    NaNozky {
        #[harvestype(skip)]
        invisible: bool,
        developer: &'dev Developer,
        #[harvestype(rename(Name))]
        title: &'title str,
        controls: u8,
        level_count: String,
    },
}
///A helper trait for exposing the types of `Videogame`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub(super) trait HarvestedFields {
    ///The type of the `BachAVrah` variant's `title` field.
    type BachAVrahTitle;
    ///The type of the `BachAVrah` variant's `release_year` field.
    type BachAVrahReleaseYear;
    ///The type of the `BachAVrah` variant's `developer` field.
    type BachAVrahDeveloper;
    ///The type of the `BachAVrah` variant's `level_count` field.
    type BachAVrahLevelCount;
    ///The type of the `BachAVrah` variant's `theme_colour` field.
    type BachAVrahThemeColor;
    ///The type of the `BachAVrah` variant's `players` field.
    type BachAVrahPlayers;
    ///The type of the `KingdomTwoCrowns` variant's `1` field.
    type KingdomTwoCrownsCoinCount;
    ///The type of the `KingdomTwoCrowns` variant's `2` field.
    type KingdomTwoCrownsField2;
    ///The type of the `NaNozky` variant's `developer` field.
    type NaNozkyDeveloper;
    ///The type of the `NaNozky` variant's `title` field.
    type NaNozkyName;
    ///The type of the `NaNozky` variant's `controls` field.
    type NaNozkyControls;
    ///The type of the `NaNozky` variant's `level_count` field.
    type NaNozkyLevelCount;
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
    type BachAVrahTitle = &'title str;
    type BachAVrahReleaseYear = u16;
    type BachAVrahDeveloper = &'dev Developer;
    type BachAVrahLevelCount = u32;
    type BachAVrahThemeColor = String;
    type BachAVrahPlayers = [bool; PLAYER_COUNT];
    type KingdomTwoCrownsCoinCount = i32;
    type KingdomTwoCrownsField2 = bool;
    type NaNozkyDeveloper = &'dev Developer;
    type NaNozkyName = &'title str;
    type NaNozkyControls = u8;
    type NaNozkyLevelCount = String;
}
