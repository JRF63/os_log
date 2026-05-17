use std::sync::LazyLock;

use crate::{ParseSpecifierError, PeekableCharIndices};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrivacySpecifier {
    Public,
    Private,
    Sensitive,
}

impl PrivacySpecifier {
    pub fn parse(
        char_indices: &mut PeekableCharIndices<'_>,
        start: usize,
    ) -> Result<(Option<PrivacySpecifier>, Option<String>), ParseSpecifierError> {
        static REGEX: LazyLock<regex::Regex> = LazyLock::new(|| {
            let pattern = concat!(
                "^[[:space:]]*",
                "(private|public|sensitive|mask\\.[^[:space:],}]*)",
                "[[:space:]]*(,|})"
            );
            regex::Regex::new(pattern).unwrap()
        });

        let mut privacy_spec = None;
        let mut mask_type = None;

        // Evaluate the `LazyLock` outside the while loop for efficiency
        let re = LazyLock::force(&REGEX);

        let mut stop_parsing_privacy_spec = false;
        while !stop_parsing_privacy_spec {
            let char_indices_clone = char_indices.clone();

            if let Some(mat) = re.captures(char_indices_clone.as_str()) {
                let full_match = mat.get(0).unwrap();
                // TODO: Optimize this. `std::str::Chars` has an `Iterator::advance_by` impl.
                for _ in 0..full_match.as_str().chars().count() {
                    char_indices.next();
                }

                let first_group = mat.get(1).unwrap();
                let privacy_str = first_group.as_str();

                if privacy_str.starts_with("mask") {
                    // TODO: Warn about invalid mask_type's maybe via proc_macro_warning::Warning?
                    mask_type = Some(privacy_str.strip_prefix("mask.").unwrap().to_owned());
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

        Ok((privacy_spec, mask_type))
    }
}

#[cfg(test)]
fn gen_char_indices<'a>(format_str: &'a str) -> PeekableCharIndices<'a> {
    let mut char_indices = PeekableCharIndices::new(format_str);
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
