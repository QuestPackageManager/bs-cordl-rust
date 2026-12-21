use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CubemapFace")]
cordl_type! {
    #[il2cpp("UnityEngine", "CubemapFace")]
    enum CubemapFace: i32 {
        NegativeX = 1i32,
        NegativeY = 3i32,
        NegativeZ = 5i32,
        PositiveX = 0i32,
        PositiveY = 2i32,
        PositiveZ = 4i32,
        Unknown = -1i32,
    }
}
