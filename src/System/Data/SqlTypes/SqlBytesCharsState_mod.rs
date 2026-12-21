use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SqlTypes+SqlBytesCharsState")]
cordl_type! {
    #[il2cpp("System.Data.SqlTypes", "SqlBytesCharsState")]
    enum SqlBytesCharsState: i32 {
        Buffer = 1i32,
        Null = 0i32,
        Stream = 3i32,
    }
}
