use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+VrsResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "VrsResources", feature = "UnityEngine+Rendering+VrsResources")]
    class VrsResources: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub conversionProfilingSampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
            pub visualizationProfilingSampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
            pub conversionLutBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub visualizationLutBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub textureComputeShader: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub textureReduceKernel: i32,
            pub textureCopyKernel: i32,
            pub tileSize: crate::UnityEngine::Vector2Int,
            pub validatedShadingRateFragmentSizeBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_VisualizationShader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_VisualizationMaterial: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            inst fn AllocFragmentSizeBuffer();
            inst fn Dispose();
            inst fn DisposeResources();
            virtual(1) fn Finalize();
            inst fn InitComputeShader(resources: __il::Gc<crate::UnityEngine::Rendering::VrsRenderPipelineRuntimeResources>) -> bool;
            inst fn InitializeResources(resources: __il::Gc<crate::UnityEngine::Rendering::VrsRenderPipelineRuntimeResources>);
            ctor fn New(resources: __il::Gc<crate::UnityEngine::Rendering::VrsRenderPipelineRuntimeResources>);
            static fn TryFindKernel(computeShader: __il::Gc<crate::UnityEngine::ComputeShader>, name: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn _ctor(resources: __il::Gc<crate::UnityEngine::Rendering::VrsRenderPipelineRuntimeResources>) = ".ctor";
            inst fn get_visualizationMaterial() -> __il::Gc<crate::UnityEngine::Material>;
        }
    }
}
