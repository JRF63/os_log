use crate::{ParseSpecifierError, PeekableCharIndices};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LengthModifier {}

impl LengthModifier {
    pub fn parse(
        char_indices: &mut PeekableCharIndices<'_>,
        start: usize,
    ) -> Result<Option<LengthModifier>, ParseSpecifierError> {
        // TODO
        Ok(None)
    }
}
