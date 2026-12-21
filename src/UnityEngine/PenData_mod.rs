use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PenData")]
cordl_type! {
    #[il2cpp("UnityEngine", "PenData", feature = "UnityEngine+PenData")]
    struct PenData {
        fields {
            pub position: crate::UnityEngine::Vector2,
            pub tilt: crate::UnityEngine::Vector2,
            pub penStatus: crate::UnityEngine::PenStatus,
            pub twist: f32,
            pub pressure: f32,
            pub contactType: crate::UnityEngine::PenEventType,
            pub deltaPos: crate::UnityEngine::Vector2,
        }
    }
}
