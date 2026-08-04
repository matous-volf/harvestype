use crate::extraction::{
    exposure::{Exposure, ExposureInput},
    field::Field,
};
use darling::{FromVariant, ast::Fields};
use syn::Ident;

#[derive(FromVariant)]
#[darling(attributes(harvestype))]
struct VariantInput {
    ident: Ident,
    fields: Fields<Field>,
    #[darling(flatten)]
    exposure_input: ExposureInput,
}

pub(crate) struct Variant {
    pub(crate) ident: Ident,
    pub(crate) fields: Fields<Field>,
    pub(crate) exposure: Exposure,
}

impl FromVariant for Variant {
    fn from_variant(variant: &syn::Variant) -> darling::Result<Self> {
        VariantInput::from_variant(variant).and_then(TryInto::try_into)
    }
}

impl TryFrom<VariantInput> for Variant {
    type Error = darling::Error;

    fn try_from(
        VariantInput {
            ident,
            fields,
            exposure_input,
        }: VariantInput,
    ) -> Result<Self, Self::Error> {
        Ok(Self {
            ident,
            fields,
            exposure: exposure_input.try_into()?,
        })
    }
}
