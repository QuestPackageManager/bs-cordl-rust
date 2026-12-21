use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Settings+SmoothCameraSettings")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "SmoothCameraSettings", feature = "BeatSaber+Settings+SmoothCameraSettings")]
    struct SmoothCameraSettings {
        fields {
            pub enabled: bool,
            pub fov: f32,
            pub smoothPosition: f32,
            pub smoothRotation: f32,
            pub thirdPersonEnabled: bool,
            pub thirdPersonPosition: crate::Unity::Mathematics::float3,
            pub thirdPersonRotation: crate::Unity::Mathematics::float3,
        }
    }
}
