use os_log_parse::{
    ConstantOrArg, ConversionSpecifier, ParseSpecifierError, PeekableCharIndices,
    parse_next_specifier,
};
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{
    Expr, LitStr, Token,
    parse::{Parse, ParseStream},
    parse_quote,
    punctuated::Punctuated,
};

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

pub fn os_log_format_buffer_size(
    input: proc_macro2::TokenStream,
) -> syn::Result<proc_macro2::TokenStream> {
    let shared_args: SharedArgs = syn::parse2(input)?;

    let format_str = shared_args.format_str.value();
    let args = &shared_args.args;
    let layout = parse_format_str(&format_str, args).expect("TODO handle error");

    Ok(quote! { 12 })
}

// TODO: Try using `&'a Expr` instead of `Expr`
#[derive(Default)]
struct ArgData {
    expr: Option<Expr>,
    kind: Option<ArgDataKind>,
    size: Option<usize>,
    count: Option<Expr>,
    precision: Option<Expr>,
    field_width: Option<Expr>,
    flags: u8,
    mask_type: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ArgDataKind {
    Scalar = 0,
    Count,
    String,
    Pointer,
    ObjCObj,
    WideString,
    Errno,
    Mask,
}

// TODO: Size is based on type of Expr
// Impl as a trait associated constant
enum LayoutSize {
    Concrete(usize),
    Unevaluated(Expr),
}

struct OSLogBufferItem {
    expr: Option<Expr>,
    kind: ArgDataKind,
    const_value: usize,
    size: LayoutSize,
    flags: u8,
    mask_type: Option<String>,
}

impl OSLogBufferItem {
    const PRIVATE: u8 = 0x1;
    const PUBLIC: u8 = 0x2;
    const SENSITIVE: u8 = 0x4 | OSLogBufferItem::PRIVATE;

    fn new(
        kind: ArgDataKind,
        expr: Option<Expr>,
        size: LayoutSize,
        flags: u8,
        mask_type: Option<String>,
    ) -> Self {
        Self {
            expr,
            kind,
            const_value: 0,
            size,
            flags,
            mask_type,
        }
    }

    fn get_descriptor_byte(&self) -> u8 {
        self.flags | (self.kind as u8) << 4
    }
}

pub struct Layout {
    items: Vec<OSLogBufferItem>,
}

impl Layout {
    fn get_summary_byte(&self) -> u8 {
        let mut result = 0;

        // If has a private or sensitive item
        if self
            .items
            .iter()
            .any(|item| item.flags & OSLogBufferItem::PRIVATE != 0)
        {
            result |= 1;
        }

        // If has a non-scalar item or an item with a mask
        if self
            .items
            .iter()
            .any(|item| item.kind != ArgDataKind::Scalar || item.mask_type.is_some())
        {
            result |= 2;
        }

        result
    }

    fn get_num_args_byte(&self) -> u8 {
        // TODO: Return an error when > u8::MAX
        self.items.len().try_into().unwrap()
    }
}

pub fn parse_format_str(
    format_str: &str,
    args: &Punctuated<Expr, Token![,]>,
) -> Result<Layout, ParseSpecifierError> {
    // TODO: Could prob use a std::slice::Iter<u8>
    let mut char_indices = PeekableCharIndices::new(format_str);
    let mut arg_index = 0usize;

    let get_arg = |index: usize| -> Result<&Expr, ParseSpecifierError> {
        match args.get(index) {
            Some(expr) => Ok(expr),
            None => Err(ParseSpecifierError::IndexOutOfBounds(index)),
        }
    };

    let mut args_data = Vec::new();

    while char_indices.peek().is_some() {
        let Some(spec) = parse_next_specifier(&mut char_indices, &mut arg_index)? else {
            continue;
        };

        let kind = match spec.conversion_spec.unwrap() {
            ConversionSpecifier::sArg => ArgDataKind::String,
            ConversionSpecifier::SArg => ArgDataKind::WideString,
            ConversionSpecifier::PArg => ArgDataKind::Pointer,
            ConversionSpecifier::ObjCObjArg => ArgDataKind::ObjCObj,
            ConversionSpecifier::PrintErrno => {
                // ArgsDataKind::Errno
                continue; // Skip
            }
            _ => ArgDataKind::Scalar,
        };

        let expr = if let Some(index) = spec.arg_index {
            get_arg(index)?.clone()
        } else {
            todo!("Missing argument")
        };

        let mut data = ArgData {
            expr: Some(expr),
            kind: Some(kind),
            ..Default::default()
        };

        let conversion_spec = spec.conversion_spec.unwrap();
        match conversion_spec {
            ConversionSpecifier::sArg | ConversionSpecifier::SArg | ConversionSpecifier::PArg => {
                match spec.precision {
                    Some(ConstantOrArg::Constant(size)) => data.size = Some(size),
                    Some(ConstantOrArg::Arg(index)) => data.count = Some(get_arg(index)?.clone()),
                    None => {
                        if conversion_spec == ConversionSpecifier::PArg {
                            panic!() // length must be supplied with pointer format specifier
                        }
                    }
                }
            }
            _ => {
                if let Some(ConstantOrArg::Arg(index)) = spec.precision {
                    data.precision = Some(get_arg(index)?.clone());
                }
            }
        }

        if let Some(ConstantOrArg::Arg(index)) = spec.field_width {
            data.field_width = Some(get_arg(index)?.clone());
        }

        match spec.privacy_spec {
            Some(os_log_parse::PrivacySpecifier::Public) => {
                data.flags |= OSLogBufferItem::PUBLIC;
            }
            Some(os_log_parse::PrivacySpecifier::Private) => {
                data.flags |= OSLogBufferItem::PRIVATE;
            }
            Some(os_log_parse::PrivacySpecifier::Sensitive) => {
                data.flags |= OSLogBufferItem::SENSITIVE;
            }
            None => (), // TODO: Verify if this is correct
        }

        data.mask_type = spec.mask_type;

        args_data.push(data);
    }

    let mut layout_items = Vec::new();

    // TODO: Maybe merge this with the while loop above
    for data in args_data {
        if let Some(mask_type) = data.mask_type {
            layout_items.push(OSLogBufferItem::new(
                ArgDataKind::Mask,
                None,
                LayoutSize::Concrete(8),
                0,
                Some(mask_type),
            ));
        }

        let mut add_field = |value: Option<Expr>, kind: ArgDataKind| {
            if let Some(value) = value {
                layout_items.push(OSLogBufferItem::new(
                    kind,
                    Some(value.clone()),
                    LayoutSize::Unevaluated(value),
                    0,
                    None,
                ));
            }
        };
        add_field(data.field_width, ArgDataKind::Scalar);
        add_field(data.precision, ArgDataKind::Scalar);
        add_field(data.count, ArgDataKind::Count);

        if let Some(const_value) = data.size {
            let mut item = OSLogBufferItem::new(
                ArgDataKind::Count,
                None,
                LayoutSize::Concrete(std::mem::size_of::<std::ffi::c_int>()),
                data.flags,
                None,
            );
            item.const_value = const_value;
            layout_items.push(item);
        }

        if let Some(kind) = data.kind {
            let expr = data.expr.unwrap();
            let size = if kind == ArgDataKind::Errno {
                LayoutSize::Concrete(0)
            } else {
                LayoutSize::Unevaluated(expr.clone())
            };
            layout_items.push(OSLogBufferItem::new(
                kind,
                Some(expr),
                size,
                data.flags,
                None,
            ));
        } else {
            let expr = data.expr.unwrap();
            let size = LayoutSize::Unevaluated(expr.clone());
            layout_items.push(OSLogBufferItem::new(
                ArgDataKind::Scalar,
                Some(expr),
                size,
                data.flags,
                None,
            ));
        }
    }

    Ok(Layout {
        items: layout_items,
    })
}

#[test]
fn test_os_log_format_buffer_size_public_string() {
    #[allow(unused)]
    let cstr = c"hello";
    let input = quote! { "%{public}s", cstr.as_ptr() };
    let output = os_log_format_buffer_size(input).unwrap();

    let expected = quote! { 12 };
    assert_eq!(output.to_string(), expected.to_string());
}
