use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeBakingResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeBakingResources", feature = "UnityEngine+Rendering+ProbeVolumeBakingResources")]
    class ProbeVolumeBakingResources: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
            crate::UnityEngine::Rendering::IRenderPipelineResources,
        }
        fields {
            pub m_Version: i32,
            pub dilationShader: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub subdivideSceneCS: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub voxelizeSceneShader: __il::Gc<crate::UnityEngine::Shader>,
            pub traceVirtualOffsetCS: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub traceVirtualOffsetRT: __il::Gc<crate::UnityEngine::Rendering::RayTracingShader>,
            pub skyOcclusionCS: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub skyOcclusionRT: __il::Gc<crate::UnityEngine::Rendering::RayTracingShader>,
            pub renderingLayerCS: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub renderingLayerRT: __il::Gc<crate::UnityEngine::Rendering::RayTracingShader>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_version() -> i32;
        }
    }
}
