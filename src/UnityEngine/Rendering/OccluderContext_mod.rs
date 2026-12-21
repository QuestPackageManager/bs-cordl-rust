use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OccluderContext")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OccluderContext", feature = "UnityEngine+Rendering+OccluderContext")]
    struct OccluderContext {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub version: i32,
            pub depthBufferSize: crate::UnityEngine::Vector2Int,
            pub subviewData: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::OccluderDerivedData>,
            pub subviewValidMask: i32,
            pub occluderMipBounds: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::OccluderMipBounds>,
            pub occluderMipLayoutSize: crate::UnityEngine::Vector2Int,
            pub occluderDepthPyramidSize: crate::UnityEngine::Vector2Int,
            pub occluderDepthPyramid: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub occlusionDebugOverlaySize: i32,
            pub occlusionDebugOverlay: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub debugNeedsClear: bool,
            pub constantBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub constantBufferData: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::OccluderDepthPyramidConstants>,
        }
        consts {
            k_FirstDepthMipIndex: i32 = 3i32;
            k_MaxOccluderMips: i32 = 8i32;
            k_MaxSilhouettePlanes: i32 = 6i32;
            k_MaxSubviewsPerView: i32 = 6i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+OccluderContext+ShaderIDs")]
            pub ShaderIDs = crate::UnityEngine::Rendering::OccluderContext_ShaderIDs;
        }
        methods {
            inst fn AllocateTexturesIfNecessary(debugOverlayEnabled: bool);
            inst fn CreateFarDepthPyramid(cmd: __il::Gc<crate::UnityEngine::Rendering::ComputeCommandBuffer>, occluderParams: __il::ByRef<crate::UnityEngine::Rendering::OccluderParameters>, occluderSubviewUpdates: crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::OccluderSubviewUpdate>, occluderHandles: __il::ByRef<crate::UnityEngine::Rendering::OccluderHandles>, silhouettePlanes: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Plane>, occluderDepthPyramidCS: __il::Gc<crate::UnityEngine::ComputeShader>, occluderDepthDownscaleKernel: i32);
            inst fn Dispose();
            inst fn GetDebugOutput() -> crate::UnityEngine::Rendering::OcclusionCullingDebugOutput;
            inst fn Import(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>) -> crate::UnityEngine::Rendering::OccluderHandles;
            inst fn IsSubviewValid(subviewIndex: i32) -> bool;
            inst fn PrepareOccluders(occluderParams: __il::ByRef<crate::UnityEngine::Rendering::OccluderParameters>);
            static fn SetKeyword(cmd: __il::Gc<crate::UnityEngine::Rendering::ComputeCommandBuffer>, cs: __il::Gc<crate::UnityEngine::ComputeShader>, keyword: __il::ByRef<crate::UnityEngine::Rendering::LocalKeyword>, value: bool);
            inst fn SetupFarDepthPyramidConstants(occluderSubviewUpdates: crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::OccluderSubviewUpdate>, silhouettePlanes: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Plane>) -> crate::UnityEngine::Rendering::OccluderDepthPyramidConstants;
            inst fn UpdateMipBounds();
            inst fn get_depthBufferSizeInOccluderPixels() -> crate::UnityEngine::Vector2;
            inst fn get_subviewCount() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OccluderContext+ShaderIDs")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OccluderContext/ShaderIDs", feature = "UnityEngine+Rendering+OccluderContext+ShaderIDs")]
    class OccluderContext_ShaderIDs: __il::Il2CppObject {}
}
