#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum ConversionSpecifier {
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

impl ConversionSpecifier {
    pub fn new(c: char) -> Self {
        match c {
            '%' => ConversionSpecifier::PercentArg,
            'A' => ConversionSpecifier::AArg,
            'E' => ConversionSpecifier::EArg,
            'F' => ConversionSpecifier::FArg,
            'G' => ConversionSpecifier::GArg,
            'X' => ConversionSpecifier::XArg,
            'a' => ConversionSpecifier::aArg,
            'c' => ConversionSpecifier::cArg,
            'd' => ConversionSpecifier::dArg,
            'e' => ConversionSpecifier::eArg,
            'f' => ConversionSpecifier::fArg,
            'g' => ConversionSpecifier::gArg,
            'i' => ConversionSpecifier::iArg,
            'n' => ConversionSpecifier::nArg,
            'o' => ConversionSpecifier::oArg,
            'p' => ConversionSpecifier::pArg,
            's' => ConversionSpecifier::sArg,
            'u' => ConversionSpecifier::uArg,
            'x' => ConversionSpecifier::xArg,
            // C23.
            'b' => ConversionSpecifier::bArg,
            'B' => ConversionSpecifier::BArg,
            // POSIX specific.
            'C' => ConversionSpecifier::CArg,
            'S' => ConversionSpecifier::SArg,
            // Apple extension for os_log
            'P' => ConversionSpecifier::PArg,
            // Objective-C.
            '@' => ConversionSpecifier::ObjCObjArg,
            // Glibc specific.
            'm' => ConversionSpecifier::PrintErrno,

            // Apple-specific.
            'D' => ConversionSpecifier::DArg,
            'O' => ConversionSpecifier::OArg,
            'U' => ConversionSpecifier::UArg,

            // ISO/IEC TR 18037 (fixed-point) specific.
            'r' => ConversionSpecifier::rArg,
            'k' => ConversionSpecifier::kArg,
            'K' => ConversionSpecifier::KArg,
            'R' => ConversionSpecifier::RArg,
            _ => ConversionSpecifier::InvalidSpecifier,
        }
    }
}
