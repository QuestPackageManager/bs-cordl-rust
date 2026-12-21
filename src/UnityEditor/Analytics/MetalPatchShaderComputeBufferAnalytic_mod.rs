use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+MetalPatchShaderComputeBufferAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "MetalPatchShaderComputeBufferAnalytic", feature = "UnityEditor+Analytics+MetalPatchShaderComputeBufferAnalytic")]
    class MetalPatchShaderComputeBufferAnalytic: crate::UnityEngine::Analytics::AnalyticsEventBase {
        methods {
            static fn CreateMetalPatchShaderComputeBufferAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::MetalPatchShaderComputeBufferAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
