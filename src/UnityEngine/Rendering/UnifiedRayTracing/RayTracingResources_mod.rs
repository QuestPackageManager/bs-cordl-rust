use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+RayTracingResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "RayTracingResources", feature = "UnityEngine+Rendering+UnifiedRayTracing+RayTracingResources")]
    class RayTracingResources: __il::Il2CppObject {
        fields {
            pub _geometryPoolKernels_k__BackingField: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub _copyBuffer_k__BackingField: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub _copyPositions_k__BackingField: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub _bitHistogram_k__BackingField: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub _scatter_k__BackingField: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub _blockReducePart_k__BackingField: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub _blockScan_k__BackingField: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub _buildHlbvh_k__BackingField: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub _restructureBvh_k__BackingField: __il::Gc<crate::UnityEngine::ComputeShader>,
        }
        methods {
            inst fn LoadFromAssetBundle(assetBundle: __il::Gc<crate::UnityEngine::AssetBundle>);
            inst fn LoadFromRenderPipelineResources() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_bitHistogram() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_blockReducePart() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_blockScan() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_buildHlbvh() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_copyBuffer() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_copyPositions() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_geometryPoolKernels() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_restructureBvh() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_scatter() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn set_bitHistogram(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_blockReducePart(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_blockScan(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_buildHlbvh(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_copyBuffer(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_copyPositions(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_geometryPoolKernels(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_restructureBvh(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_scatter(value: __il::Gc<crate::UnityEngine::ComputeShader>);
        }
    }
}
