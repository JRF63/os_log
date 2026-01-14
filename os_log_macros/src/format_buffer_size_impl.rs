use proc_macro2::Literal;
use quote::quote;
use syn::{
    Expr, LitStr, Token,
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
};
// use syn::parse_macro_input;

struct SharedArgs {
    pub format_str: LitStr,
    pub args: Punctuated<Expr, Token![,]>,
}

impl Parse for SharedArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let format_str: LitStr = input.parse()?;

        // If there's a comma, parse the rest as expressions
        let mut args = Punctuated::new();
        if input.peek(Token![,]) {
            // Consume the comma
            input.parse::<Token![,]>()?;

            args = Punctuated::parse_terminated(input)?;
        }

        Ok(SharedArgs { format_str, args })
    }
}

pub fn os_log_format_buffer_size(input: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
    todo!()
}
