mod privacy_specifier;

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
