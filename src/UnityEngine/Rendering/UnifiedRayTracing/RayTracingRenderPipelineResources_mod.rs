use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+RayTracingRenderPipelineResources"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "RayTracingRenderPipelineResources", feature = "UnityEngine+Rendering+UnifiedRayTracing+RayTracingRenderPipelineResources")]
    class RayTracingRenderPipelineResources: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
            crate::UnityEngine::Rendering::IRenderPipelineResources,
        }
        fields {
            pub m_Version: i32,
            pub m_GeometryPoolKernels: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_CopyBuffer: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_CopyPositions: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_BitHistogram: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_BlockReducePart: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_BlockScan: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_BuildHlbvh: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_RestructureBvh: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_Scatter: __il::Gc<crate::UnityEngine::ComputeShader>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_BitHistogram() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_BlockReducePart() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_BlockScan() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_BuildHlbvh() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_CopyBuffer() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_CopyPositions() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_GeometryPoolKernels() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_RestructureBvh() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_Scatter() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_version() -> i32;
            inst fn set_BitHistogram(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_BlockReducePart(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_BlockScan(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_BuildHlbvh(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_CopyBuffer(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_CopyPositions(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_GeometryPoolKernels(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_RestructureBvh(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_Scatter(value: __il::Gc<crate::UnityEngine::ComputeShader>);
        }
    }
}
