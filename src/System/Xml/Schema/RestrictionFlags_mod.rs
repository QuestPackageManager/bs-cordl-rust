use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+RestrictionFlags")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "RestrictionFlags")]
    enum RestrictionFlags: i32 {
        Enumeration = 16i32,
        FractionDigits = 2048i32,
        Length = 1i32,
        MaxExclusive = 128i32,
        MaxInclusive = 64i32,
        MaxLength = 4i32,
        MinExclusive = 512i32,
        MinInclusive = 256i32,
        MinLength = 2i32,
        Pattern = 8i32,
        TotalDigits = 1024i32,
        WhiteSpace = 32i32,
    }
}
