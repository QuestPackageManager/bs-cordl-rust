use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SqlTypes+EComparison")]
cordl_type! {
    #[il2cpp("System.Data.SqlTypes", "EComparison")]
    enum EComparison: i32 {
        EQ = 2i32,
        GE = 3i32,
        GT = 4i32,
        LE = 1i32,
        LT = 0i32,
        NE = 5i32,
    }
}
