use std::ffi::c_void;

#[repr(transparent)]
pub struct ObjectiveCObject(*mut c_void);

impl ObjectiveCObject {
    pub unsafe fn from_raw_ptr(ptr: *mut c_void) -> Self {
        Self(ptr)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseSpecifierError {
    InteriorNul(usize),
    IncompleteSpecifier(usize),
    ZeroForPositionalArg(usize, usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PrivacySpecifier {
    Public,
    Private,
    Sensitive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
enum ConversionSpecifier {
    InvalidSpecifier,
    PercentArg,
    AArg,
    EArg,
    FArg,
    GArg,
    XArg,
    aArg,
    cArg,
    dArg,
    eArg,
    fArg,
    gArg,
    iArg,
    nArg,
    oArg,
    pArg,
    sArg,
    uArg,
    xArg,
    bArg,
    FreeBSDbArg,
    BArg,
    CArg,
    SArg,
    PArg,
    ObjCObjArg,
    PrintErrno,
    rArg,
    DArg,
    OArg,
    UArg,
    kArg,
    KArg,
    RArg,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FormatStringSpecifier {
    positional_arg: Option<usize>,
    privacy_spec: Option<PrivacySpecifier>,
    mask_type: Option<String>,
    field_width: Option<usize>,
}

fn parse_next_specifier(
    format_str: &str,
) -> Result<Option<FormatStringSpecifier>, ParseSpecifierError> {
    const NO_SPECIFIER: usize = usize::MAX;

    let mut start = NO_SPECIFIER;

    let mut char_indices = format_str.char_indices().peekable();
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

    let mut specifier = FormatStringSpecifier {
        positional_arg: None,
        privacy_spec: None,
        mask_type: None,
        field_width: None,
    };

    fn parse_amount(
        char_indices: &mut std::iter::Peekable<std::str::CharIndices<'_>>,
    ) -> Option<usize> {
        let mut position = 0usize;
        let mut has_digits = false;

        while let Some((_, c)) = char_indices.peek() {
            match c.to_digit(10) {
                Some(value) => {
                    has_digits = true;
                    position = position * 10 + value as usize
                }
                None => {
                    if has_digits {
                        return Some(position);
                    } else {
                        break;
                    }
                }
            }
            char_indices.next();
        }

        None
    }

    // Positional arg
    if let Some(&(i, _)) = char_indices.peek() {
        let pos_arg_start = i;

        let mut pos_arg_char_indices = char_indices.clone();
        let amount = parse_amount(&mut pos_arg_char_indices);
        let Some((next_i, next_char)) = pos_arg_char_indices.next() else {
            return Err(ParseSpecifierError::IncompleteSpecifier(start));
        };

        if let Some(position) = amount
            && next_char == '$'
        {
            // Input was %0$ even though this starts at %1$
            if position == 0 {
                return Err(ParseSpecifierError::ZeroForPositionalArg(
                    pos_arg_start,
                    next_i,
                ));
            } else {
                specifier.positional_arg = Some(position);
            }

            char_indices = pos_arg_char_indices;
        } else {
            // Clang doesn't seem to treat this as an error
            return Ok(None);
        }
    } else {
        return Err(ParseSpecifierError::IncompleteSpecifier(start));
    }

    // Privacy
    if let Some((_, c)) = char_indices.peek() {
        if *c == '{' {
            char_indices.next(); // Skip past '{'

            let pattern = "^[[:space:]]*
                           (private|public|sensitive|mask\\.[^[:space:],}]*)
                           [[:space:]]*(,|})";
            let re = regex::Regex::new(pattern).unwrap();

            let mut privacy_spec = None;

            let mut stop_parsing_privacy_spec = false;
            while !stop_parsing_privacy_spec {
                // Get current index for slicing
                let mut get_current_index = || -> Result<usize, ParseSpecifierError> {
                    match char_indices.peek() {
                        Some((i, _)) => Ok(*i),
                        None => Err(ParseSpecifierError::IncompleteSpecifier(start)),
                    }
                };

                if let Some(mat) = re.captures(&format_str[(get_current_index()?)..]) {
                    let full_match = mat.get(0).unwrap();
                    // TODO: Optimize this. `std::str::Chars` has an `Iterator::advance_by` impl.
                    for _ in 0..full_match.as_str().chars().count() {
                        char_indices.next();
                    }

                    let first_group = mat.get(1).unwrap();
                    let privacy_str = first_group.as_str();

                    if privacy_str.starts_with("mask") {
                        let mask_type = privacy_str.strip_prefix("mask.").unwrap();
                        // TODO: Warn about invalid mask_type's
                        specifier.mask_type = Some(mask_type.to_owned());
                    } else {
                        match privacy_str {
                            "sensitive" => privacy_spec = Some(PrivacySpecifier::Sensitive),
                            "private" if privacy_spec != Some(PrivacySpecifier::Sensitive) => {
                                privacy_spec = Some(PrivacySpecifier::Private)
                            }
                            "public" if privacy_spec.is_none() => {
                                privacy_spec = Some(PrivacySpecifier::Public)
                            }
                            _ => (),
                        }
                    }

                    let last_group = mat.get(2).unwrap();
                    if last_group.as_str() == "}" {
                        stop_parsing_privacy_spec = true;
                    }
                } else {
                    let is_comma_or_brace = |(_, c): (usize, char)| match c {
                        ',' => true,
                        '}' => {
                            stop_parsing_privacy_spec = true;
                            true
                        }
                        _ => false,
                    };
                    if !char_indices.any(is_comma_or_brace) {
                        return Err(ParseSpecifierError::IncompleteSpecifier(start));
                    }
                }
            }

            specifier.privacy_spec = privacy_spec;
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
    {
        let arg_index: Option<&mut usize> = None; // TODO: This is a parameter to the function

        match arg_index {
            // ParseNonPositionAmount
            Some(arg_index) => {
                let Some(&(_, c)) = char_indices.peek() else {
                    return Err(ParseSpecifierError::IncompleteSpecifier(start));
                };
                let field_width = if c == '*' {
                    char_indices.next();
                    let tmp = *arg_index;
                    *arg_index += 1;
                    Some(tmp)
                } else {
                    parse_amount(&mut char_indices)
                };
                specifier.field_width = field_width;
            }
            None => todo!(),
        }
    }

    if char_indices.peek().is_none() {
        return Err(ParseSpecifierError::IncompleteSpecifier(start));
    }

    // Precision
    if let Some((_, '.')) = char_indices.peek() {
        char_indices.next(); // Skip past '.'

        if char_indices.peek().is_none() {
            return Err(ParseSpecifierError::IncompleteSpecifier(start));
        }

        // TODO: ParsePrecision

        if char_indices.peek().is_none() {
            return Err(ParseSpecifierError::IncompleteSpecifier(start));
        }
    }

    // TODO: ParseVectorModifier
    // TODO: ParseLengthModifier

    if let Some((_, '[')) = char_indices.peek() {
        // TODO: objective-c
    }

    if let Some((i, '\0')) = char_indices.peek() {
        return Err(ParseSpecifierError::InteriorNul(*i));
    }

    let mut k = ConversionSpecifier::InvalidSpecifier;
    if let Some((_, c)) = char_indices.peek() {
        match c {
            '%' => {
                k = ConversionSpecifier::PercentArg;
            }
            'A' => {
                k = ConversionSpecifier::AArg;
            }
            'E' => {
                k = ConversionSpecifier::EArg;
            }
            'F' => {
                k = ConversionSpecifier::FArg;
            }
            'G' => {
                k = ConversionSpecifier::GArg;
            }
            'X' => {
                k = ConversionSpecifier::XArg;
            }
            'a' => {
                k = ConversionSpecifier::aArg;
            }
            'c' => {
                k = ConversionSpecifier::cArg;
            }
            'd' => {
                k = ConversionSpecifier::dArg;
            }
            'e' => {
                k = ConversionSpecifier::eArg;
            }
            'f' => {
                k = ConversionSpecifier::fArg;
            }
            'g' => {
                k = ConversionSpecifier::gArg;
            }
            'i' => {
                k = ConversionSpecifier::iArg;
            }
            'n' => {
                k = ConversionSpecifier::nArg;
            }
            'o' => {
                k = ConversionSpecifier::oArg;
            }
            'p' => {
                k = ConversionSpecifier::pArg;
            }
            's' => {
                k = ConversionSpecifier::sArg;
            }
            'u' => {
                k = ConversionSpecifier::uArg;
            }
            'x' => {
                k = ConversionSpecifier::xArg;
            }
            // C23.
            'b' => {
                if false {
                    k = ConversionSpecifier::FreeBSDbArg;
                }
                // int followed by char *
                else {
                    k = ConversionSpecifier::bArg;
                }
            }
            'B' => {
                k = ConversionSpecifier::BArg;
            }
            // POSIX specific.
            'C' => {
                k = ConversionSpecifier::CArg;
            }
            'S' => {
                k = ConversionSpecifier::SArg;
            }
            // Apple extension for os_log
            'P' => {
                k = ConversionSpecifier::PArg;
            }
            // Objective-C.
            '@' => {
                k = ConversionSpecifier::ObjCObjArg;
            }
            // Glibc specific.
            'm' => {
                k = ConversionSpecifier::PrintErrno;
            }
            'r' => {
                // Fixed-point
                k = ConversionSpecifier::rArg;
            }
            // Apple-specific.
            'D' => {
                k = ConversionSpecifier::DArg;
            }
            'O' => {
                k = ConversionSpecifier::OArg;
            }
            'U' => {
                k = ConversionSpecifier::UArg;
            }
            // ISO/IEC TR 18037 (fixed-point) specific.
            // NOTE: 'r' is handled up above since FreeBSD also supports %r.
            'k' => {
                // Fixed-point
                k = ConversionSpecifier::kArg;
            }
            'K' => {
                // Fixed-point
                k = ConversionSpecifier::KArg;
            }
            'R' => {
                // Fixed-point
                k = ConversionSpecifier::RArg;
            }
            _ => (),
        }
    }

    println!("{:?}", k);

    if k == ConversionSpecifier::InvalidSpecifier {
        todo!(); // HandleInvalidPrintfConversionSpecifier
    }

    Ok(Some(specifier))
}

#[test]
fn test_parse_next_specifier() {
    assert_eq!(
        parse_next_specifier("%"),
        Err(ParseSpecifierError::IncompleteSpecifier(0))
    );
    assert_eq!(
        parse_next_specifier("a%"),
        Err(ParseSpecifierError::IncompleteSpecifier(1))
    );
    assert_eq!(
        parse_next_specifier("aa%"),
        Err(ParseSpecifierError::IncompleteSpecifier(2))
    );
}

#[test]
fn test_zero_for_positional_arg() {
    assert_eq!(
        parse_next_specifier("%0"),
        Err(ParseSpecifierError::IncompleteSpecifier(0))
    );
    assert_eq!(
        parse_next_specifier("%0$"),
        Err(ParseSpecifierError::ZeroForPositionalArg(1, 2))
    );
}
