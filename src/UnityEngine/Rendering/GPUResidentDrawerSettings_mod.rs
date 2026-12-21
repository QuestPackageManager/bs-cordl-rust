use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUResidentDrawerSettings", feature = "UnityEngine+Rendering+GPUResidentDrawerSettings")]
    struct GPUResidentDrawerSettings {
        fields {
            pub mode: crate::UnityEngine::Rendering::GPUResidentDrawerMode,
            pub supportDitheringCrossFade: bool,
            pub enableOcclusionCulling: bool,
            pub allowInEditMode: bool,
            pub smallMeshScreenPercentage: f32,
            pub errorShader: __il::Gc<crate::UnityEngine::Shader>,
            pub loadingShader: __il::Gc<crate::UnityEngine::Shader>,
        }
    }
}
