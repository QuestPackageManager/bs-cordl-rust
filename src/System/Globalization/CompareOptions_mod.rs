use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+CompareOptions")]
cordl_type! {
    #[il2cpp("System.Globalization", "CompareOptions")]
    enum CompareOptions: i32 {
        IgnoreCase = 1i32,
        IgnoreKanaType = 8i32,
        IgnoreNonSpace = 2i32,
        IgnoreSymbols = 4i32,
        IgnoreWidth = 16i32,
        None = 0i32,
        Ordinal = 1073741824i32,
        OrdinalIgnoreCase = 268435456i32,
        StringSort = 536870912i32,
    }
}
