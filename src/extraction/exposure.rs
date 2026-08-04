use crate::extraction::parse_meta_list;
use darling::FromMeta;
use syn::Ident;

#[derive(FromMeta)]
pub(super) struct ExposureInput {
    #[darling(default, with = parse_meta_list)]
    rename: Option<Ident>,
    #[darling(default)]
    skip: bool,
}

pub(crate) enum Exposure {
    Standard,
    Rename(Ident),
    Skip,
}

impl TryFrom<ExposureInput> for Exposure {
    type Error = darling::Error;

    fn try_from(ExposureInput { rename, skip }: ExposureInput) -> Result<Self, Self::Error> {
        match (rename, skip) {
            (None, false) => Ok(Self::Standard),
            (None, true) => Ok(Exposure::Skip),
            (Some(rename), false) => Ok(Exposure::Rename(rename)),
            (Some(_), true) => Err(darling::Error::custom(
                "A field or variant cannot be both renamed and skipped.",
            )),
        }
    }
}
