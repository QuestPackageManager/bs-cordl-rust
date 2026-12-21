use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+Rule")]
cordl_type! {
    #[il2cpp("System.Data", "Rule")]
    enum Rule: i32 {
        Cascade = 1i32,
        None = 0i32,
        SetDefault = 3i32,
        SetNull = 2i32,
    }
}
