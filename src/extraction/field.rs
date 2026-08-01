use crate::extraction::exposure::{Exposure, ExposureInput};
use caseidae::ToTypeName;
use darling::FromField;
use proc_macro2::Span;
use quote::format_ident;
use std::fmt::Display;
use syn::{Ident, Type, spanned::Spanned};

#[derive(FromField)]
#[darling(attributes(harvestype))]
pub(super) struct FieldInput {
    pub(super) ident: Option<Ident>,
    pub(super) ty: Type,
    #[darling(flatten)]
    pub(super) exposure_input: ExposureInput,
}

pub(crate) struct Field {
    pub(crate) ident: Option<Ident>,
    pub(crate) ty: Type,
    pub(crate) exposure: Exposure,
}

impl FieldInput {
    fn span(&self) -> Span {
        let FieldInput { ident, ty, .. } = self;
        ident
            .as_ref()
            .map(|ident| ident.span())
            .unwrap_or(ty.span())
    }
}

impl FromField for Field {
    fn from_field(field: &syn::Field) -> darling::Result<Self> {
        FieldInput::from_field(field).and_then(TryInto::try_into)
    }
}

impl TryFrom<FieldInput> for Field {
    type Error = darling::Error;

    fn try_from(field_input: FieldInput) -> Result<Self, Self::Error> {
        let span = &field_input.span();
        let FieldInput {
            ident,
            ty,
            exposure_input,
        } = field_input;
        let exposure = Exposure::try_from(exposure_input).map_err(|error| error.with_span(span))?;
        Ok(Self {
            ident,
            ty,
            exposure,
        })
    }
}

pub(crate) struct FieldTypeOutput {
    pub(crate) ident: Ident,
    pub(crate) ty: Type,
}

impl FieldTypeOutput {
    pub(crate) fn from_field(
        Field {
            ident,
            ty,
            exposure,
        }: Field,
        index: usize,
        prefix: Option<impl Display>,
    ) -> Option<Self> {
        let ident = match exposure {
            Exposure::Standard => ident
                .map(|ident| ident.to_type_name())
                .unwrap_or_else(|| format_ident!("Field{index}")),
            Exposure::Rename(ident) => ident,
            Exposure::Skip => return None,
        };
        let ident = match prefix {
            Some(prefix) => format_ident!("{prefix}{ident}"),
            None => ident,
        };
        Some(Self { ident, ty })
    }
}
