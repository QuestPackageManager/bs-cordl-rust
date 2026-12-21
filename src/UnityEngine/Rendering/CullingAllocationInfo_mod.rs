use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CullingAllocationInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CullingAllocationInfo", feature = "UnityEngine+Rendering+CullingAllocationInfo")]
    struct CullingAllocationInfo {
        fields {
            pub visibleLightsPtr: __il::Gc<__il::Il2CppObject>,
            pub visibleOffscreenVertexLightsPtr: __il::Gc<__il::Il2CppObject>,
            pub visibleReflectionProbesPtr: __il::Gc<__il::Il2CppObject>,
            pub visibleLightCount: i32,
            pub visibleOffscreenVertexLightCount: i32,
            pub visibleReflectionProbeCount: i32,
        }
    }
}
