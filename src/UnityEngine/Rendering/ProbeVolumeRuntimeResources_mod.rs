use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeRuntimeResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeRuntimeResources", feature = "UnityEngine+Rendering+ProbeVolumeRuntimeResources")]
    class ProbeVolumeRuntimeResources: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
            crate::UnityEngine::Rendering::IRenderPipelineResources,
        }
        fields {
            pub m_Version: i32,
            pub probeVolumeBlendStatesCS: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub probeVolumeUploadDataCS: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub probeVolumeUploadDataL2CS: __il::Gc<crate::UnityEngine::ComputeShader>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_version() -> i32;
        }
    }
}
