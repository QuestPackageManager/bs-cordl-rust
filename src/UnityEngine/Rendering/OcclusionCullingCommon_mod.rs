use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OcclusionCullingCommon")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OcclusionCullingCommon", feature = "UnityEngine+Rendering+OcclusionCullingCommon")]
    class OcclusionCullingCommon: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_DebugOcclusionTestMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_OccluderDebugViewMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_OcclusionDebugCS: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_ClearOcclusionDebugKernel: i32,
            pub m_OccluderDepthPyramidCS: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_OccluderDepthDownscaleKernel: i32,
            pub m_FrameIndex: i32,
            pub m_SilhouettePlaneCache: crate::UnityEngine::Rendering::SilhouettePlaneCache,
            pub m_ViewIDToIndexMap: crate::Unity::Collections::NativeParallelHashMap_2<i32, i32>,
            pub m_OccluderContextData: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::OccluderContext>>,
            pub m_OccluderContextSlots: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::OcclusionCullingCommon_OccluderContextSlot>,
            pub m_FreeOccluderContexts: crate::Unity::Collections::NativeList_1<i32>,
            pub m_CommonShaderVariables: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::OcclusionCullingCommonShaderVariables>,
            pub m_CommonConstantBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub m_DebugShaderVariables: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::OcclusionCullingDebugShaderVariables>,
            pub m_DebugConstantBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub m_ProfilingSamplerUpdateOccluders: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
            pub m_ProfilingSamplerOcclusionTestOverlay: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
            pub m_ProfilingSamplerOccluderOverlay: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+OcclusionCullingCommon+DebugOccluderViewData")]
            pub DebugOccluderViewData = crate::UnityEngine::Rendering::OcclusionCullingCommon_DebugOccluderViewData;
            #[cfg(feature = "UnityEngine+Rendering+OcclusionCullingCommon+OccluderContextSlot")]
            pub OccluderContextSlot = crate::UnityEngine::Rendering::OcclusionCullingCommon_OccluderContextSlot;
            #[cfg(feature = "UnityEngine+Rendering+OcclusionCullingCommon+OccluderOverlayPassData")]
            pub OccluderOverlayPassData = crate::UnityEngine::Rendering::OcclusionCullingCommon_OccluderOverlayPassData;
            #[cfg(feature = "UnityEngine+Rendering+OcclusionCullingCommon+OcclusionTestOverlayPassData")]
            pub OcclusionTestOverlayPassData = crate::UnityEngine::Rendering::OcclusionCullingCommon_OcclusionTestOverlayPassData;
            #[cfg(feature = "UnityEngine+Rendering+OcclusionCullingCommon+OcclusionTestOverlaySetupPassData")]
            pub OcclusionTestOverlaySetupPassData = crate::UnityEngine::Rendering::OcclusionCullingCommon_OcclusionTestOverlaySetupPassData;
            #[cfg(feature = "UnityEngine+Rendering+OcclusionCullingCommon+ShaderIDs")]
            pub ShaderIDs = crate::UnityEngine::Rendering::OcclusionCullingCommon_ShaderIDs;
            #[cfg(feature = "UnityEngine+Rendering+OcclusionCullingCommon+UpdateOccludersPassData")]
            pub UpdateOccludersPassData = crate::UnityEngine::Rendering::OcclusionCullingCommon_UpdateOccludersPassData;
        }
        methods {
            inst fn CreateFarDepthPyramid(cmd: __il::Gc<crate::UnityEngine::Rendering::ComputeCommandBuffer>, occluderParams: __il::ByRef<crate::UnityEngine::Rendering::OccluderParameters>, occluderSubviewUpdates: crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::OccluderSubviewUpdate>, occluderHandles: __il::ByRef<crate::UnityEngine::Rendering::OccluderHandles>);
            inst fn DeleteContext(viewInstanceID: i32);
            inst fn DispatchDebugClear(cmd: __il::Gc<crate::UnityEngine::Rendering::ComputeCommandBuffer>, viewInstanceID: i32);
            inst fn Dispose();
            inst fn GetOccluderContext(viewInstanceID: i32, occluderContext: __il::ByRefMut<crate::UnityEngine::Rendering::OccluderContext>) -> bool;
            inst fn GetOcclusionTestDebugOutput(viewInstanceID: i32) -> crate::UnityEngine::Rendering::OcclusionCullingDebugOutput;
            inst fn HasOccluderContext(viewInstanceID: i32) -> bool;
            inst fn Init(resources: __il::Gc<crate::UnityEngine::Rendering::GPUResidentDrawerResources>);
            ctor fn New();
            inst fn NewContext(viewInstanceID: i32) -> i32;
            inst fn PrepareCulling(cmd: __il::Gc<crate::UnityEngine::Rendering::ComputeCommandBuffer>, occluderCtx: __il::ByRef<crate::UnityEngine::Rendering::OccluderContext>, settings: __il::ByRef<crate::UnityEngine::Rendering::OcclusionCullingSettings>, subviewSettings: __il::ByRef<crate::UnityEngine::Rendering::InstanceOcclusionTestSubviewSettings>, shader: __il::ByRef<crate::UnityEngine::Rendering::OcclusionTestComputeShader>, useOcclusionDebug: bool);
            inst fn PrepareOccluders(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, occluderParams: __il::ByRef<crate::UnityEngine::Rendering::OccluderParameters>) -> crate::UnityEngine::Rendering::OccluderHandles;
            inst fn RenderDebugOccluderOverlay(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, debugSettings: __il::Gc<crate::UnityEngine::Rendering::DebugDisplayGPUResidentDrawer>, screenPos: crate::UnityEngine::Vector2, maxHeight: f32, colorBuffer: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn RenderDebugOcclusionTestOverlay(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, debugSettings: __il::Gc<crate::UnityEngine::Rendering::DebugDisplayGPUResidentDrawer>, viewInstanceID: i32, colorBuffer: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            static fn SetDebugPyramid(cmd: __il::Gc<crate::UnityEngine::Rendering::ComputeCommandBuffer>, shader: __il::ByRef<crate::UnityEngine::Rendering::OcclusionTestComputeShader>, kernel: i32, occluderHandles: __il::ByRef<crate::UnityEngine::Rendering::OccluderHandles>);
            static fn SetDepthPyramid(cmd: __il::Gc<crate::UnityEngine::Rendering::ComputeCommandBuffer>, shader: __il::ByRef<crate::UnityEngine::Rendering::OcclusionTestComputeShader>, kernel: i32, occluderHandles: __il::ByRef<crate::UnityEngine::Rendering::OccluderHandles>);
            inst fn UpdateFrame();
            inst fn UpdateInstanceOccluders(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, occluderParams: __il::ByRef<crate::UnityEngine::Rendering::OccluderParameters>, occluderSubviewUpdates: crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::OccluderSubviewUpdate>) -> bool;
            inst fn UpdateOccluderStats(debugStats: __il::Gc<crate::UnityEngine::Rendering::DebugRendererBatcherStats>);
            inst fn UpdateSilhouettePlanes(viewInstanceID: i32, planes: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Plane>);
            static fn UseOcclusionDebug(occluderCtx: __il::ByRef<crate::UnityEngine::Rendering::OccluderContext>) -> bool;
            inst fn _RenderDebugOcclusionTestOverlay_b__29_1(data: __il::Gc<crate::UnityEngine::Rendering::OcclusionCullingCommon_OcclusionTestOverlayPassData>, ctx: crate::UnityEngine::Rendering::RenderGraphModule::RasterGraphContext) = "<RenderDebugOcclusionTestOverlay>b__29_1";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OcclusionCullingCommon+DebugOccluderViewData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OcclusionCullingCommon/DebugOccluderViewData", feature = "UnityEngine+Rendering+OcclusionCullingCommon+DebugOccluderViewData")]
    struct OcclusionCullingCommon_DebugOccluderViewData {
        fields {
            pub passIndex: i32,
            pub viewport: crate::UnityEngine::Rect,
            pub valid: bool,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OcclusionCullingCommon+OccluderContextSlot")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OcclusionCullingCommon/OccluderContextSlot", feature = "UnityEngine+Rendering+OcclusionCullingCommon+OccluderContextSlot")]
    struct OcclusionCullingCommon_OccluderContextSlot {
        fields {
            pub valid: bool,
            pub lastUsedFrameIndex: i32,
            pub viewInstanceID: i32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OcclusionCullingCommon+OccluderOverlayPassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OcclusionCullingCommon/OccluderOverlayPassData", feature = "UnityEngine+Rendering+OcclusionCullingCommon+OccluderOverlayPassData")]
    class OcclusionCullingCommon_OccluderOverlayPassData: __il::Il2CppObject {
        fields {
            pub debugMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub occluderTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub viewport: crate::UnityEngine::Rect,
            pub passIndex: i32,
            pub validRange: crate::UnityEngine::Vector2,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+OcclusionCullingCommon+OcclusionTestOverlayPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OcclusionCullingCommon/OcclusionTestOverlayPassData", feature = "UnityEngine+Rendering+OcclusionCullingCommon+OcclusionTestOverlayPassData")]
    class OcclusionCullingCommon_OcclusionTestOverlayPassData: __il::Il2CppObject {
        fields {
            pub debugPyramid: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+OcclusionCullingCommon+OcclusionTestOverlaySetupPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OcclusionCullingCommon/OcclusionTestOverlaySetupPassData", feature = "UnityEngine+Rendering+OcclusionCullingCommon+OcclusionTestOverlaySetupPassData")]
    class OcclusionCullingCommon_OcclusionTestOverlaySetupPassData: __il::Il2CppObject {
        fields {
            pub cb: crate::UnityEngine::Rendering::OcclusionCullingDebugShaderVariables,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OcclusionCullingCommon+ShaderIDs")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OcclusionCullingCommon/ShaderIDs", feature = "UnityEngine+Rendering+OcclusionCullingCommon+ShaderIDs")]
    class OcclusionCullingCommon_ShaderIDs: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OcclusionCullingCommon+UpdateOccludersPassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OcclusionCullingCommon/UpdateOccludersPassData", feature = "UnityEngine+Rendering+OcclusionCullingCommon+UpdateOccludersPassData")]
    class OcclusionCullingCommon_UpdateOccludersPassData: __il::Il2CppObject {
        fields {
            pub occluderParams: crate::UnityEngine::Rendering::OccluderParameters,
            pub occluderSubviewUpdates: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::OccluderSubviewUpdate>>,
            pub occluderHandles: crate::UnityEngine::Rendering::OccluderHandles,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
