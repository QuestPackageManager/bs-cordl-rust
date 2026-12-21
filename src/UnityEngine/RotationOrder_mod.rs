use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RotationOrder")]
cordl_type! {
    #[il2cpp("UnityEngine", "RotationOrder")]
    enum RotationOrder: i32 {
        OrderXYZ = 0i32,
        OrderXZY = 1i32,
        OrderYXZ = 3i32,
        OrderYZX = 2i32,
        OrderZXY = 4i32,
        OrderZYX = 5i32,
    }
}
