use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TransparencySortMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "TransparencySortMode")]
    enum TransparencySortMode: i32 {
        CustomAxis = 3i32,
        Default = 0i32,
        Orthographic = 2i32,
        Perspective = 1i32,
    }
}
