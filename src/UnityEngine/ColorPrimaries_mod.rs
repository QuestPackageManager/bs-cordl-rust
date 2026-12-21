use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ColorPrimaries")]
cordl_type! {
    #[il2cpp("UnityEngine", "ColorPrimaries")]
    enum ColorPrimaries: i32 {
        P3 = 2i32,
        Rec2020 = 1i32,
        Rec709 = 0i32,
        Unknown = -1i32,
    }
}
