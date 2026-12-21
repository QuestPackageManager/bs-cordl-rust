use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeDebugResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeDebugResources", feature = "UnityEngine+Rendering+ProbeVolumeDebugResources")]
    class ProbeVolumeDebugResources: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
            crate::UnityEngine::Rendering::IRenderPipelineResources,
        }
        fields {
            pub m_Version: i32,
            pub probeVolumeDebugShader: __il::Gc<crate::UnityEngine::Shader>,
            pub probeVolumeFragmentationDebugShader: __il::Gc<crate::UnityEngine::Shader>,
            pub probeVolumeSamplingDebugShader: __il::Gc<crate::UnityEngine::Shader>,
            pub probeVolumeOffsetDebugShader: __il::Gc<crate::UnityEngine::Shader>,
            pub probeSamplingDebugMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub numbersDisplayTex: __il::Gc<crate::UnityEngine::Texture2D>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_version() -> i32;
        }
    }
}
