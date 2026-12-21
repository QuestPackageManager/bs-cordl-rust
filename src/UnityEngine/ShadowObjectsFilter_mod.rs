use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ShadowObjectsFilter")]
cordl_type! {
    #[il2cpp("UnityEngine", "ShadowObjectsFilter")]
    enum ShadowObjectsFilter: i32 {
        AllObjects = 0i32,
        DynamicOnly = 1i32,
        StaticOnly = 2i32,
    }
}
