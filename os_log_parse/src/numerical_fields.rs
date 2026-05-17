use crate::{ConstantOrArg, ParseSpecifierError, PeekableCharIndices};

fn parse_amount(char_indices: &mut PeekableCharIndices<'_>) -> Option<ConstantOrArg> {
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
                    return Some(ConstantOrArg::Constant(position));
                } else {
                    break;
                }
            }
        }
        char_indices.next();
    }

    None
}

fn parse_non_position_amount(
    char_indices: &mut PeekableCharIndices<'_>,
    start: usize,
    arg_index: &mut usize,
) -> Result<Option<ConstantOrArg>, ParseSpecifierError> {
    let Some((_, c)) = char_indices.peek() else {
        return Err(ParseSpecifierError::IncompleteSpecifier(start));
    };
    let field_width = if c == '*' {
        char_indices.next(); // Consume '*'

        // Store current value of arg_index then increment it
        let tmp = *arg_index;
        *arg_index += 1;

        // Return stored arg_index
        Some(ConstantOrArg::Arg(tmp))
    } else {
        parse_amount(char_indices)
    };
    Ok(field_width)
}

fn parse_position_amount(
    char_indices: &mut PeekableCharIndices<'_>,
    start: usize,
) -> Result<Option<ConstantOrArg>, ParseSpecifierError> {
    let Some((pos_arg_start, c)) = char_indices.peek() else {
        return Err(ParseSpecifierError::IncompleteSpecifier(start));
    };

    let field_width = if c == '*' {
        let mut pos_arg_char_indices = char_indices.clone();
        pos_arg_char_indices.next(); // Consume '*'

        let amount = parse_amount(&mut pos_arg_char_indices);

        let Some((next_i, next_char)) = pos_arg_char_indices.next() else {
            return Err(ParseSpecifierError::IncompleteSpecifier(start));
        };
        match (amount, next_char == '$') {
            (Some(ConstantOrArg::Constant(0)), true) => {
                // Input was *0$
                return Err(ParseSpecifierError::ZeroForPositionalArg(
                    pos_arg_start,
                    next_i,
                ));
            }
            (Some(ConstantOrArg::Constant(position)), true) => {
                *char_indices = pos_arg_char_indices;
                Some(ConstantOrArg::Arg(position))
            }
            (Some(ConstantOrArg::Arg(_)), _) | (None, _) | (_, false) => {
                return Err(ParseSpecifierError::InvalidPosition(pos_arg_start, next_i));
            }
        }
    } else {
        parse_amount(char_indices)
    };

    Ok(field_width)
}

pub fn parse_positional_arg(
    char_indices: &mut PeekableCharIndices<'_>,
    start: usize,
) -> Result<Option<usize>, ParseSpecifierError> {
    if let Some((i, _)) = char_indices.peek() {
        let pos_arg_start = i;

        let mut pos_arg_char_indices = char_indices.clone();
        let amount = parse_amount(&mut pos_arg_char_indices);
        let Some((next_i, next_char)) = pos_arg_char_indices.next() else {
            return Err(ParseSpecifierError::IncompleteSpecifier(start));
        };

        match amount {
            Some(ConstantOrArg::Constant(position)) if next_char == '$' => {
                // Input was %0$ even though this starts at %1$
                if position == 0 {
                    return Err(ParseSpecifierError::ZeroForPositionalArg(
                        pos_arg_start,
                        next_i,
                    ));
                }

                *char_indices = pos_arg_char_indices;
                Ok(Some(position - 1))
            }
            _ => todo!(),
        }

        // if let Some(position) = amount
        //     && next_char == '$'
        // {
        //     // Input was %0$ even though this starts at %1$
        //     if position == 0 {
        //         return Err(ParseSpecifierError::ZeroForPositionalArg(
        //             pos_arg_start,
        //             next_i,
        //         ));
        //     }

        //     *char_indices = pos_arg_char_indices;
        //     Ok(Some(position - 1))
        // } else {
        //     Ok(None)
        // }
    } else {
        Err(ParseSpecifierError::IncompleteSpecifier(start))
    }
}

pub fn parse_field_width(
    char_indices: &mut PeekableCharIndices<'_>,
    start: usize,
    arg_index: Option<&mut usize>,
) -> Result<Option<ConstantOrArg>, ParseSpecifierError> {
    match arg_index {
        Some(arg_index) => parse_non_position_amount(char_indices, start, arg_index),
        None => parse_position_amount(char_indices, start),
    }
}

pub fn parse_precision(
    char_indices: &mut PeekableCharIndices<'_>,
    start: usize,
    arg_index: Option<&mut usize>,
) -> Result<Option<ConstantOrArg>, ParseSpecifierError> {
    parse_field_width(char_indices, start, arg_index)
}

pub fn parse_vector_modifier(
    _char_indices: &mut PeekableCharIndices<'_>,
    _start: usize,
) -> Result<Option<usize>, ParseSpecifierError> {
    // TODO: Maybe support OpenCL
    Ok(None)
}
