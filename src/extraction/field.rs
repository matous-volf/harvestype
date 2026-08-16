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
    pub(crate) doc_text: String,
}

impl FieldTypeOutput {
    pub(crate) fn from_field(
        Field {
            ident: field_ident,
            ty,
            exposure,
        }: Field,
        index: usize,
        enum_variant_name: Option<impl Display>,
    ) -> Option<Self> {
        let type_ident = match exposure {
            Exposure::Standard => field_ident
                .as_ref()
                .map(|ident| ident.to_type_name())
                .unwrap_or_else(|| format_ident!("Field{index}")),
            Exposure::Rename(ident) => ident,
            Exposure::Skip => return None,
        };
        let type_ident = match enum_variant_name.as_ref() {
            Some(enum_variant_name) => format_ident!("{enum_variant_name}{type_ident}"),
            None => type_ident,
        };
        let doc_text = format!(
            "The type of the{} `{}` field.",
            enum_variant_name
                .map(|name| format!(" `{name}` variant's"))
                .unwrap_or_else(|| "".to_owned()),
            field_ident
                .map(|ident| ident.to_string())
                .unwrap_or_else(|| index.to_string())
        );
        Some(Self {
            ident: type_ident,
            ty,
            doc_text,
        })
    }
}
