use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRInputRayData")]
cordl_type! {
    #[il2cpp("", "OVRInputRayData", feature = "OVRInputRayData")]
    struct OVRInputRayData {
        fields {
            pub IsActive: bool,
            pub ActivationStrength: f32,
            pub IsOverCanvas: bool,
            pub DistanceToCanvas: f32,
            pub WorldPosition: crate::UnityEngine::Vector3,
            pub WorldNormal: crate::UnityEngine::Vector3,
        }
    }
}
