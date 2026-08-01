pub(crate) mod exposure;
pub(crate) mod field;
pub(crate) mod variant;

use syn::parse::Parse;

pub(crate) fn parse_meta_list<Parsed: Parse>(meta: &syn::Meta) -> darling::Result<Option<Parsed>> {
    Ok(Some(meta.require_list()?.parse_args()?))
}
