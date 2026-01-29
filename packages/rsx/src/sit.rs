use crate::CallBody;
use syn::parse::{Parse, ParseStream};
use syn::Result;
use quote::ToTokens;

pub struct SitCallBody(pub CallBody);

impl Parse for SitCallBody {
    fn parse(input: ParseStream) -> Result<Self> {
        let body: CallBody = input.parse()?;
        Ok(SitCallBody(body))
    }
}

impl ToTokens for SitCallBody {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        self.0.to_tokens(tokens)
    }
}
