use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+ECollisionBoundsStyle")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "ECollisionBoundsStyle")]
    enum ECollisionBoundsStyle: i32 {
        COLLISION_BOUNDS_STYLE_ADVANCED = 3i32,
        COLLISION_BOUNDS_STYLE_BEGINNER = 0i32,
        COLLISION_BOUNDS_STYLE_COUNT = 5i32,
        COLLISION_BOUNDS_STYLE_INTERMEDIATE = 1i32,
        COLLISION_BOUNDS_STYLE_NONE = 4i32,
        COLLISION_BOUNDS_STYLE_SQUARES = 2i32,
    }
}
