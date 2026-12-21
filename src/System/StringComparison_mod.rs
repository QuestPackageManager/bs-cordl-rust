use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+StringComparison")]
cordl_type! {
    #[il2cpp("System", "StringComparison")]
    enum StringComparison: i32 {
        CurrentCulture = 0i32,
        CurrentCultureIgnoreCase = 1i32,
        InvariantCulture = 2i32,
        InvariantCultureIgnoreCase = 3i32,
        Ordinal = 4i32,
        OrdinalIgnoreCase = 5i32,
    }
}
