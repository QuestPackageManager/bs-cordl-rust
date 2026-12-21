use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ColorSpace")]
cordl_type! {
    #[il2cpp("UnityEngine", "ColorSpace")]
    enum ColorSpace: i32 {
        Gamma = 0i32,
        Linear = 1i32,
        Uninitialized = -1i32,
    }
}
