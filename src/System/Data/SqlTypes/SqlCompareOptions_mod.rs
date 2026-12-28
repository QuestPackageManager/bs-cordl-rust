use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SqlTypes+SqlCompareOptions")]
cordl_type! {
    #[il2cpp("System.Data.SqlTypes", "SqlCompareOptions")]
    enum SqlCompareOptions: i32 {
        None = 0i32,
        IgnoreCase = 1i32,
        IgnoreNonSpace = 2i32,
        IgnoreKanaType = 8i32,
        IgnoreWidth = 16i32,
        BinarySort2 = 16384i32,
        BinarySort = 32768i32,
    }
}
