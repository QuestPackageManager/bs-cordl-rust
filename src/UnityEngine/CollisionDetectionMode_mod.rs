use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CollisionDetectionMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "CollisionDetectionMode")]
    enum CollisionDetectionMode: i32 {
        Continuous = 1i32,
        ContinuousDynamic = 2i32,
        ContinuousSpeculative = 3i32,
        Discrete = 0i32,
    }
}
