use std::sync::LazyLock;

use super::ParseSpecifierError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrivacySpecifier {
    Public,
    Private,
    Sensitive,
}

impl PrivacySpecifier {
    pub fn parse(
        chars: &mut std::slice::Iter<'_, u8>,
        start: usize,
    ) -> Result<(Option<PrivacySpecifier>, Option<String>), ParseSpecifierError> {
        static REGEX: LazyLock<regex::bytes::Regex> = LazyLock::new(|| {
            let pattern = concat!(
                "^[[:space:]]*",
                "(private|public|sensitive|mask\\.[^[:space:],}]*)",
                "[[:space:]]*(,|})"
            );
            regex::bytes::Regex::new(pattern).unwrap()
        });

        let mut privacy_spec = None;
        let mut mask_type = None;

        // Evaluate the `LazyLock` outside the while loop for efficiency
        let re = LazyLock::force(&REGEX);

        'outer: loop {
            let char_indices_clone = chars.clone();

            if let Some(mat) = re.captures(char_indices_clone.as_slice()) {
                let full_match = mat.get(0).unwrap();

                // TODO: Use if stabilized:
                // char_indices.advance_by(full_match.len());
                {
                    let slice = chars.as_slice();
                    let slice = &slice[usize::min(slice.len(), full_match.len())..];
                    *chars = slice.iter();
                }

                let first_group = mat.get(1).unwrap();
                let privacy_str = first_group.as_bytes();

                if privacy_str.starts_with(b"mask") {
                    let vec = privacy_str.strip_prefix(b"mask.").unwrap().to_owned();
                    let mask = String::from_utf8(vec).unwrap();

                    // TODO: Warn about invalid mask_type's maybe via proc_macro_warning::Warning?
                    mask_type = Some(mask);
                } else {
                    match privacy_str {
                        b"sensitive" => privacy_spec = Some(PrivacySpecifier::Sensitive),
                        b"private" if privacy_spec != Some(PrivacySpecifier::Sensitive) => {
                            privacy_spec = Some(PrivacySpecifier::Private)
                        }
                        b"public" if privacy_spec.is_none() => {
                            privacy_spec = Some(PrivacySpecifier::Public)
                        }
                        _ => unreachable!(),
                    }
                }

                let last_group = mat.get(2).unwrap();
                if last_group.as_bytes() == b"}" {
                    break;
                }
            } else {
                for &b in chars.by_ref() {
                    match b {
                        b',' => continue 'outer,
                        b'}' => break 'outer,
                        _ => (),
                    }
                }
                return Err(ParseSpecifierError::IncompleteSpecifier(start));
            }
        }

        Ok((privacy_spec, mask_type))
    }
}

#[cfg(test)]
fn gen_char_indices<'a>(format_str: &'a str) -> std::slice::Iter<'a, u8> {
    let mut char_indices = format_str.as_bytes().iter();
    char_indices.next();
    char_indices.next();
    char_indices
}

#[test]
fn test_parse_privacy_specifier_basic() {
    let start = 0;

    let format_str = "%{public}s";
    let mut char_indices = gen_char_indices(format_str);
    assert_eq!(
        PrivacySpecifier::parse(&mut char_indices, start),
        Ok((Some(PrivacySpecifier::Public), None))
    );

    let format_str = "%{public, private}s";
    let mut char_indices = gen_char_indices(format_str);
    assert_eq!(
        PrivacySpecifier::parse(&mut char_indices, start),
        Ok((Some(PrivacySpecifier::Private), None))
    );

    let format_str = "%{public, private, sensitive}s";
    let mut char_indices = gen_char_indices(format_str);
    assert_eq!(
        PrivacySpecifier::parse(&mut char_indices, start),
        Ok((Some(PrivacySpecifier::Sensitive), None))
    );
}

#[test]
fn test_parse_privacy_specifier_ignore_others() {
    let start = 0;

    let format_str = "%{darwin.errno}d";
    let mut char_indices = gen_char_indices(format_str);
    assert_eq!(
        PrivacySpecifier::parse(&mut char_indices, start),
        Ok((None, None))
    );

    let format_str = "%{public, darwin.errno}d";
    let mut char_indices = gen_char_indices(format_str);
    assert_eq!(
        PrivacySpecifier::parse(&mut char_indices, start),
        Ok((Some(PrivacySpecifier::Public), None))
    );

    let format_str = "%{darwin.errno, public}d";
    let mut char_indices = gen_char_indices(format_str);
    assert_eq!(
        PrivacySpecifier::parse(&mut char_indices, start),
        Ok((Some(PrivacySpecifier::Public), None))
    );
}
