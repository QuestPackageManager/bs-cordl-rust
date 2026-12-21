use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+FogMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "FogMode")]
    enum FogMode: i32 {
        Exponential = 2i32,
        ExponentialSquared = 3i32,
        Linear = 1i32,
    }
}
