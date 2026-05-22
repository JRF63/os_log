mod conversion_specifier;
mod length_modifier;
mod numerical_fields;
mod privacy_specifier;

use std::str::CharIndices;

pub use crate::{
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
    InvalidConversionSpecifier(usize),
    MissingConversionSpecifier,
    IndexOutOfBounds(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstantOrArg {
    Constant(usize),
    Arg(usize),
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FormatStringSpecifier {
    pub arg_index: Option<usize>,
    pub privacy_spec: Option<PrivacySpecifier>,
    pub mask_type: Option<String>,
    pub field_width: Option<ConstantOrArg>,
    pub precision: Option<ConstantOrArg>,
    pub vector_num_elts: Option<usize>,
    pub length_modifier: Option<LengthModifier>,
    pub conversion_spec: Option<ConversionSpecifier>,
}

#[derive(Debug, Clone)]
pub struct PeekableCharIndices<'a> {
    inner: CharIndices<'a>,
}

impl<'a> PeekableCharIndices<'a> {
    pub fn new(s: &'a str) -> Self {
        Self {
            inner: s.char_indices(),
        }
    }

    pub fn peek(&self) -> Option<(usize, char)> {
        match self.inner.as_str().chars().next() {
            Some(c) => {
                let i = self.inner.offset();
                Some((i, c))
            }
            None => None,
        }
    }

    pub fn as_str(&self) -> &str {
        self.inner.as_str()
    }
}

impl<'a> std::iter::Iterator for PeekableCharIndices<'a> {
    type Item = (usize, char);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        self.inner.next()
    }

    #[inline]
    fn count(self) -> usize {
        self.inner.count()
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }

    #[inline]
    fn last(mut self) -> Option<(usize, char)> {
        self.inner.next_back()
    }
}

pub fn parse_next_specifier(
    // format_str: &str,
    char_indices: &mut PeekableCharIndices<'_>,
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
    specifier.arg_index = parse_positional_arg(char_indices, start)?;

    // Privacy
    if let Some((_, c)) = char_indices.peek() {
        if c == '{' {
            char_indices.next(); // Skip past '{'

            let (privacy_spec, mask_type) = PrivacySpecifier::parse(char_indices, start)?;
            specifier.privacy_spec = privacy_spec;
            specifier.mask_type = mask_type;
        }
    } else {
        return Err(ParseSpecifierError::IncompleteSpecifier(start));
    }

    while let Some((_, c)) = char_indices.peek() {
        match c {
            '\'' | '-' | '+' | ' ' | '#' | '0' => {
                char_indices.next();
            }
            _ => break,
        }
    }
    if char_indices.peek().is_none() {
        return Err(ParseSpecifierError::IncompleteSpecifier(start));
    }

    // Field width
    specifier.field_width = parse_field_width(
        char_indices,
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
            char_indices,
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
    specifier.vector_num_elts = parse_vector_modifier(char_indices, start)?;

    // Length modifier
    specifier.length_modifier = LengthModifier::parse(char_indices, start)?;

    if let Some((_, '[')) = char_indices.peek() {
        // TODO: objective-c
    }

    if let Some((i, '\0')) = char_indices.peek() {
        return Err(ParseSpecifierError::InteriorNul(i));
    }

    match char_indices.next() {
        Some((i, c)) => match ConversionSpecifier::new(c) {
            Some(conversion_spec) => specifier.conversion_spec = Some(conversion_spec),
            None => return Err(ParseSpecifierError::InvalidConversionSpecifier(i)),
        },
        None => return Err(ParseSpecifierError::MissingConversionSpecifier),
    }

    // TODO: This logic seems wrong. Should be:
    // if (CS.consumesDataArgument() && !FS.usesPositionalArg())
    if specifier.arg_index.is_none() {
        specifier.arg_index = Some(*arg_index);
        *arg_index += 1;
    }

    Ok(Some(specifier))
}

#[test]
fn test_parse_next_specifier() {
    let mut arg_index = 0;

    let mut char_indices = PeekableCharIndices::new("%");
    assert_eq!(
        parse_next_specifier(&mut char_indices, &mut arg_index),
        Err(ParseSpecifierError::IncompleteSpecifier(0))
    );

    let mut char_indices = PeekableCharIndices::new("a%");
    assert_eq!(
        parse_next_specifier(&mut char_indices, &mut arg_index),
        Err(ParseSpecifierError::IncompleteSpecifier(1))
    );

    let mut char_indices = PeekableCharIndices::new("aa%");
    assert_eq!(
        parse_next_specifier(&mut char_indices, &mut arg_index),
        Err(ParseSpecifierError::IncompleteSpecifier(2))
    );
}

#[test]
fn test_zero_for_positional_arg() {
    let mut arg_index = 0;

    let mut char_indices = PeekableCharIndices::new("%0");
    assert_eq!(
        parse_next_specifier(&mut char_indices, &mut arg_index),
        Err(ParseSpecifierError::IncompleteSpecifier(0))
    );

    let mut char_indices = PeekableCharIndices::new("%0$");
    assert_eq!(
        parse_next_specifier(&mut char_indices, &mut arg_index),
        Err(ParseSpecifierError::ZeroForPositionalArg(1, 2))
    );
}
