use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ForceMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "ForceMode")]
    enum ForceMode: i32 {
        Acceleration = 5i32,
        Force = 0i32,
        Impulse = 1i32,
        VelocityChange = 2i32,
    }
}
