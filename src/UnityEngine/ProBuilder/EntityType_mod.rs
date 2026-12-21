use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+EntityType")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "EntityType")]
    enum EntityType: i32 {
        Collider = 3i32,
        Detail = 0i32,
        Mover = 4i32,
        Occluder = 1i32,
        Trigger = 2i32,
    }
}
