mod format_buffer_size_impl;
mod format_string_name_impl;
mod parser;

#[proc_macro]
pub fn unique_format_string_name(_input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    format_string_name_impl::unique_format_string_name().into()
}

#[proc_macro]
pub fn os_log_format_buffer_size(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    format_buffer_size_impl::os_log_format_buffer_size(input.into())
        .unwrap() // TODO: Don't unwrap
        .into()
}

#[proc_macro]
pub fn os_log_format(_input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    todo!()
}
