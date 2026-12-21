use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+FrustumPlanes")]
cordl_type! {
    #[il2cpp("UnityEngine", "FrustumPlanes", feature = "UnityEngine+FrustumPlanes")]
    struct FrustumPlanes {
        fields {
            pub left: f32,
            pub right: f32,
            pub bottom: f32,
            pub top: f32,
            pub zNear: f32,
            pub zFar: f32,
        }
    }
}
