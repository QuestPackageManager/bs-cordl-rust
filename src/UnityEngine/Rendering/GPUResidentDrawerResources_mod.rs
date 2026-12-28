use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUResidentDrawerResources", feature = "UnityEngine+Rendering+GPUResidentDrawerResources")]
    class GPUResidentDrawerResources: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
            crate::UnityEngine::Rendering::IRenderPipelineResources,
        }
        fields {
            pub m_Version: crate::UnityEngine::Rendering::GPUResidentDrawerResources_Version,
            pub m_InstanceDataBufferCopyKernels: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_InstanceDataBufferUploadKernels: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_TransformUpdaterKernels: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_WindDataUpdaterKernels: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_OccluderDepthPyramidKernels: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_InstanceOcclusionCullingKernels: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_OcclusionCullingDebugKernels: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_DebugOcclusionTestPS: __il::Gc<crate::UnityEngine::Shader>,
            pub m_DebugOccluderPS: __il::Gc<crate::UnityEngine::Shader>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+GPUResidentDrawerResources+Version")]
            pub Version = crate::UnityEngine::Rendering::GPUResidentDrawerResources_Version;
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_Rendering_IRenderPipelineGraphicsSettings_get_version() -> i32 = "UnityEngine.Rendering.IRenderPipelineGraphicsSettings.get_version";
            inst fn _ctor() = ".ctor";
            inst fn get_debugOccluderPS() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_debugOcclusionTestPS() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_instanceDataBufferCopyKernels() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_instanceDataBufferUploadKernels() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_instanceOcclusionCullingKernels() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_occluderDepthPyramidKernels() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_occlusionCullingDebugKernels() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_transformUpdaterKernels() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_windDataUpdaterKernels() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn set_debugOccluderPS(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_debugOcclusionTestPS(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_instanceDataBufferCopyKernels(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_instanceDataBufferUploadKernels(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_instanceOcclusionCullingKernels(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_occluderDepthPyramidKernels(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_occlusionCullingDebugKernels(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_transformUpdaterKernels(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_windDataUpdaterKernels(value: __il::Gc<crate::UnityEngine::ComputeShader>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerResources+Version")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUResidentDrawerResources/Version")]
    enum GPUResidentDrawerResources_Version: i32 {
        Initial = 0i32,
        Count = 1i32,
        ;
        Latest = Initial,
    }
}
