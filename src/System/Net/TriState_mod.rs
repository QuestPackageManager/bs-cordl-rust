use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+TriState")]
cordl_type! {
    #[il2cpp("System.Net", "TriState")]
    enum TriState: i32 {
        False = 0i32,
        True = 1i32,
        Unspecified = -1i32,
    }
}
