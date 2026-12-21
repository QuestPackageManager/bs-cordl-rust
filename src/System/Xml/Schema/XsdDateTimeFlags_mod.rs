use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XsdDateTimeFlags")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XsdDateTimeFlags")]
    enum XsdDateTimeFlags: i32 {
        AllXsd = 255i32,
        Date = 4i32,
        DateTime = 1i32,
        GDay = 64i32,
        GMonth = 128i32,
        GMonthDay = 32i32,
        GYear = 16i32,
        GYearMonth = 8i32,
        Time = 2i32,
        XdrDateTime = 512i32,
        XdrDateTimeNoTz = 256i32,
        XdrTimeNoTz = 1024i32,
    }
}
