use crate::ParseSpecifierError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LengthModifier {}

impl LengthModifier {
    pub fn parse(
        char_indices: &mut std::iter::Peekable<std::str::CharIndices<'_>>,
        start: usize,
    ) -> Result<Option<LengthModifier>, ParseSpecifierError> {
        // TODO
        Ok(None)
    }
}
