use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+FilterMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "FilterMode")]
    enum FilterMode: i32 {
        Bilinear = 1i32,
        Point = 0i32,
        Trilinear = 2i32,
    }
}
