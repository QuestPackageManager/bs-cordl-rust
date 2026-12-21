use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXBatchedEffectInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VFXBatchedEffectInfo", feature = "UnityEngine+VFX+VFXBatchedEffectInfo")]
    struct VFXBatchedEffectInfo {
        fields {
            pub vfxAsset: __il::Gc<crate::UnityEngine::VFX::VisualEffectAsset>,
            pub activeBatchCount: u32,
            pub inactiveBatchCount: u32,
            pub activeInstanceCount: u32,
            pub unbatchedInstanceCount: u32,
            pub totalInstanceCapacity: u32,
            pub maxInstancePerBatchCapacity: u32,
            pub totalGPUSizeInBytes: u64,
            pub totalCPUSizeInBytes: u64,
        }
    }
}
