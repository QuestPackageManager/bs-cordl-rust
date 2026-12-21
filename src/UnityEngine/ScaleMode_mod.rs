use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ScaleMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "ScaleMode")]
    enum ScaleMode: i32 {
        ScaleAndCrop = 1i32,
        ScaleToFit = 2i32,
        StretchToFill = 0i32,
    }
}
