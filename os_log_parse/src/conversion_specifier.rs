#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum ConversionSpecifier {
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
    pub fn new(c: char) -> Option<Self> {
        match c {
            '%' => Some(ConversionSpecifier::PercentArg),
            'A' => Some(ConversionSpecifier::AArg),
            'E' => Some(ConversionSpecifier::EArg),
            'F' => Some(ConversionSpecifier::FArg),
            'G' => Some(ConversionSpecifier::GArg),
            'X' => Some(ConversionSpecifier::XArg),
            'a' => Some(ConversionSpecifier::aArg),
            'c' => Some(ConversionSpecifier::cArg),
            'd' => Some(ConversionSpecifier::dArg),
            'e' => Some(ConversionSpecifier::eArg),
            'f' => Some(ConversionSpecifier::fArg),
            'g' => Some(ConversionSpecifier::gArg),
            'i' => Some(ConversionSpecifier::iArg),
            'n' => Some(ConversionSpecifier::nArg),
            'o' => Some(ConversionSpecifier::oArg),
            'p' => Some(ConversionSpecifier::pArg),
            's' => Some(ConversionSpecifier::sArg),
            'u' => Some(ConversionSpecifier::uArg),
            'x' => Some(ConversionSpecifier::xArg),
            // C23.
            'b' => Some(ConversionSpecifier::bArg),
            'B' => Some(ConversionSpecifier::BArg),
            // POSIX specific.
            'C' => Some(ConversionSpecifier::CArg),
            'S' => Some(ConversionSpecifier::SArg),
            // Apple extension for os_log
            'P' => Some(ConversionSpecifier::PArg),
            // Objective-C.
            '@' => Some(ConversionSpecifier::ObjCObjArg),
            // Glibc specific.
            'm' => Some(ConversionSpecifier::PrintErrno),

            // Apple-specific.
            'D' => Some(ConversionSpecifier::DArg),
            'O' => Some(ConversionSpecifier::OArg),
            'U' => Some(ConversionSpecifier::UArg),

            // ISO/IEC TR 18037 (fixed-point) specific.
            'r' => Some(ConversionSpecifier::rArg),
            'k' => Some(ConversionSpecifier::kArg),
            'K' => Some(ConversionSpecifier::KArg),
            'R' => Some(ConversionSpecifier::RArg),

            _ => None,
        }
    }
}
