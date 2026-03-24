mod conversion_specifier;
mod length_modifier;
mod numerical_fields;
mod privacy_specifier;

use std::{iter::Peekable, str::CharIndices};

use crate::{
    conversion_specifier::ConversionSpecifier,
    length_modifier::LengthModifier,
    numerical_fields::{
        parse_field_width, parse_positional_arg, parse_precision, parse_vector_modifier,
    },
    privacy_specifier::PrivacySpecifier,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseSpecifierError {
    InteriorNul(usize),
    IncompleteSpecifier(usize),
    ZeroForPositionalArg(usize, usize),
    InvalidPosition(usize, usize),
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct FormatStringSpecifier {
    arg_index: Option<usize>,
    privacy_spec: Option<PrivacySpecifier>,
    mask_type: Option<String>,
    field_width: Option<usize>,
    precision: Option<usize>,
    vector_num_elts: Option<usize>,
    length_modifier: Option<LengthModifier>,
}

fn parse_next_specifier(
    // format_str: &str,
    char_indices: &mut CharIndices<'_>,
    arg_index: &mut usize,
) -> Result<Option<FormatStringSpecifier>, ParseSpecifierError> {
    const NO_SPECIFIER: usize = usize::MAX;

    let mut specifier = FormatStringSpecifier::default();
    let mut start = NO_SPECIFIER;

    for (i, c) in char_indices.by_ref() {
        match c {
            '\0' => return Err(ParseSpecifierError::InteriorNul(i)),
            '%' => {
                start = i;
                break;
            }
            _ => (),
        }
    }

    if start == NO_SPECIFIER {
        return Ok(None);
    }

    if char_indices.peek().is_none() {
        return Err(ParseSpecifierError::IncompleteSpecifier(start));
    }

    // Positional arg
    specifier.arg_index = parse_positional_arg(&mut char_indices, start)?;

    // Privacy
    if let Some((_, c)) = char_indices.peek() {
        if *c == '{' {
            char_indices.next(); // Skip past '{'

            let (privacy_spec, mask_type) =
                PrivacySpecifier::parse(format_str, &mut char_indices, start)?;
            specifier.privacy_spec = privacy_spec;
            specifier.mask_type = mask_type;
        }
    } else {
        return Err(ParseSpecifierError::IncompleteSpecifier(start));
    }

    for (_, c) in char_indices.by_ref() {
        match c {
            '\'' | '-' | '+' | ' ' | '#' | '0' => (),
            _ => break,
        }
    }
    if char_indices.peek().is_none() {
        return Err(ParseSpecifierError::IncompleteSpecifier(start));
    }

    // Field width
    specifier.field_width = parse_field_width(
        &mut char_indices,
        start,
        // If there's a positional arg found earlier
        if specifier.arg_index.is_some() {
            None
        } else {
            Some(arg_index)
        },
    )?;
    if char_indices.peek().is_none() {
        return Err(ParseSpecifierError::IncompleteSpecifier(start));
    }

    // Precision
    if let Some((_, '.')) = char_indices.peek() {
        char_indices.next(); // Skip past '.'

        specifier.precision = parse_precision(
            &mut char_indices,
            start,
            // If there's a positional arg found earlier
            if specifier.arg_index.is_some() {
                None
            } else {
                Some(arg_index)
            },
        )?;
        if char_indices.peek().is_none() {
            return Err(ParseSpecifierError::IncompleteSpecifier(start));
        }
    }

    // Vector modifier
    specifier.vector_num_elts = parse_vector_modifier(&mut char_indices, start)?;

    // Length modifier
    specifier.length_modifier = LengthModifier::parse(&mut char_indices, start)?;

    if let Some((_, '[')) = char_indices.peek() {
        // TODO: objective-c
    }

    if let Some((i, '\0')) = char_indices.peek() {
        return Err(ParseSpecifierError::InteriorNul(*i));
    }

    let mut k = ConversionSpecifier::InvalidSpecifier;
    if let Some((_, c)) = char_indices.peek() {
        k = ConversionSpecifier::new(*c);
    }

    println!("{:?}", k);

    if k == ConversionSpecifier::InvalidSpecifier {
        todo!(); // HandleInvalidPrintfConversionSpecifier
    }

    Ok(Some(specifier))
}

pub fn parse_format_str(format_str: &str) {
    let mut char_indices = format_str.char_indices().peekable();
    let mut arg_index = 0usize;

    loop {}
}

// #[test]
// fn test_parse_next_specifier() {
//     let mut arg_index = 0;
//     assert_eq!(
//         parse_next_specifier("%", &mut arg_index),
//         Err(ParseSpecifierError::IncompleteSpecifier(0))
//     );
//     assert_eq!(
//         parse_next_specifier("a%", &mut arg_index),
//         Err(ParseSpecifierError::IncompleteSpecifier(1))
//     );
//     assert_eq!(
//         parse_next_specifier("aa%", &mut arg_index),
//         Err(ParseSpecifierError::IncompleteSpecifier(2))
//     );
// }

// #[test]
// fn test_zero_for_positional_arg() {
//     let mut arg_index = 0;
//     assert_eq!(
//         parse_next_specifier("%0", &mut arg_index),
//         Err(ParseSpecifierError::IncompleteSpecifier(0))
//     );
//     assert_eq!(
//         parse_next_specifier("%0$", &mut arg_index),
//         Err(ParseSpecifierError::ZeroForPositionalArg(1, 2))
//     );
// }
