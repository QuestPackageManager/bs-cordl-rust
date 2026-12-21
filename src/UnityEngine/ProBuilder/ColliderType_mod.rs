use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+ColliderType")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "ColliderType")]
    enum ColliderType: i32 {
        BoxCollider = 1i32,
        MeshCollider = 2i32,
        None = 0i32,
    }
}
