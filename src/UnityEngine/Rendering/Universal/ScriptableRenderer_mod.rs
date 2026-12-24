use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ScriptableRenderer")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScriptableRenderer", feature = "UnityEngine+Rendering+Universal+ScriptableRenderer")]
    class ScriptableRenderer: __il::Il2CppObject, contract = ScriptableRenderer_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _profilingExecute_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
            pub hasReleasedRTs: bool,
            pub _DebugHandler_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugHandler>,
            pub _supportedRenderingFeatures_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer_RenderingFeatures>,
            pub _unsupportedGraphicsDeviceTypes_k__BackingField: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::GraphicsDeviceType>>,
            pub m_StoreActionsOptimizationSetting: crate::UnityEngine::Rendering::Universal::StoreActionsOptimization,
            pub m_ActiveRenderPassQueue: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderPass>>>,
            pub m_RendererFeatures: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature>>>,
            pub m_CameraColorTarget: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_CameraDepthTarget: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_CameraResolveTarget: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_FirstTimeCameraColorTargetIsBound: bool,
            pub m_FirstTimeCameraDepthTargetIsBound: bool,
            pub m_IsPipelineExecuting: bool,
            pub useRenderPassEnabled: bool,
            pub m_frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>,
            pub _useDepthPriming_k__BackingField: bool,
            pub _stripShadowsOffVariants_k__BackingField: bool,
            pub _stripAdditionalLightOffVariants_k__BackingField: bool,
        }
        consts {
            k_RenderPassBlockCount: i32 = 4i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+BeginXRPassData")]
            pub BeginXRPassData = crate::UnityEngine::Rendering::Universal::ScriptableRenderer_BeginXRPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+DrawGizmosPassData")]
            pub DrawGizmosPassData = crate::UnityEngine::Rendering::Universal::ScriptableRenderer_DrawGizmosPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+DrawWireOverlayPassData")]
            pub DrawWireOverlayPassData = crate::UnityEngine::Rendering::Universal::ScriptableRenderer_DrawWireOverlayPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+DummyData")]
            pub DummyData = crate::UnityEngine::Rendering::Universal::ScriptableRenderer_DummyData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+EndXRPassData")]
            pub EndXRPassData = crate::UnityEngine::Rendering::Universal::ScriptableRenderer_EndXRPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::ScriptableRenderer_PassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+Profiling")]
            pub Profiling = crate::UnityEngine::Rendering::Universal::ScriptableRenderer_Profiling;
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+RenderBlocks")]
            pub RenderBlocks = crate::UnityEngine::Rendering::Universal::ScriptableRenderer_RenderBlocks;
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+RenderPassBlock")]
            pub RenderPassBlock = crate::UnityEngine::Rendering::Universal::ScriptableRenderer_RenderPassBlock;
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+RenderingFeatures")]
            pub RenderingFeatures = crate::UnityEngine::Rendering::Universal::ScriptableRenderer_RenderingFeatures;
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+VFXProcessCameraPassData")]
            pub VFXProcessCameraPassData = crate::UnityEngine::Rendering::Universal::ScriptableRenderer_VFXProcessCameraPassData;
        }
        methods {
            inst fn AddRenderPasses(renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            inst fn AdjustAndGetScreenMSAASamples(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, useIntermediateColorTarget: bool) -> i32;
            inst fn BeginRenderGraphXRRendering(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>);
            static fn CalculateBillboardProperties(worldToCameraMatrix: __il::ByRef<crate::UnityEngine::Matrix4x4>, billboardTangent: __il::ByRefMut<crate::UnityEngine::Vector3>, billboardNormal: __il::ByRefMut<crate::UnityEngine::Vector3>, cameraXZAngle: __il::ByRefMut<f32>);
            inst fn CalculateSplitEventRange(startInjectionPoint: crate::UnityEngine::Rendering::Universal::RenderPassEvent, targetEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent, startEvent: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderPassEvent>, splitEvent: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderPassEvent>, endEvent: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderPassEvent>);
            inst fn Clear(cameraType: crate::UnityEngine::Rendering::Universal::CameraRenderType);
            static fn ClearRenderingState(cmd: __il::Gc<crate::UnityEngine::Rendering::IBaseCommandBuffer>);
            inst fn ConfigureCameraTarget(colorTarget: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, depthTarget: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            inst fn Dispose_0() = "Dispose";
            virtual(11) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn DrawRenderGraphGizmos(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, color: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, depth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, gizmoSubset: crate::UnityEngine::Rendering::GizmoSubset);
            inst fn DrawRenderGraphWireOverlay(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, color: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            virtual(20) fn EnableSwapBufferMSAA(enable: bool);
            inst fn EndRenderGraphXRRendering(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>);
            inst fn EnqueuePass(pass: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderPass>);
            inst fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            inst fn FinishRenderGraphRendering(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            virtual(14) fn FinishRendering(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            static fn GetCameraClearFlag_ByRefMut0(cameraData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::CameraData>) -> crate::UnityEngine::Rendering::ClearFlag = "GetCameraClearFlag";
            static fn GetCameraClearFlag_UniversalCameraData1(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>) -> crate::UnityEngine::Rendering::ClearFlag = "GetCameraClearFlag";
            inst fn InitRenderGraphFrame(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>);
            inst fn InternalFinishRenderingCommon(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, resolveFinalTarget: bool);
            inst fn IsSceneFilteringEnabled(camera: __il::Gc<crate::UnityEngine::Camera>) -> bool;
            ctor fn New(data: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRendererData>);
            virtual(15) fn OnBeginRenderGraphFrame();
            virtual(17) fn OnEndRenderGraphFrame();
            virtual(18) fn OnFinishRenderGraphRendering(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn OnPreCullRenderPasses(cameraData: __il::ByRef<crate::UnityEngine::Rendering::Universal::CameraData>);
            virtual(16) fn OnRecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, context: crate::UnityEngine::Rendering::ScriptableRenderContext);
            inst fn ProcessVFXCameraCommand(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>);
            inst fn RecordCustomRenderGraphPassesInEventRange(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, eventStart: crate::UnityEngine::Rendering::Universal::RenderPassEvent, eventEnd: crate::UnityEngine::Rendering::Universal::RenderPassEvent);
            inst fn RecordCustomRenderGraphPasses_RenderGraph_RenderPassEvent1(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, injectionPoint: crate::UnityEngine::Rendering::Universal::RenderPassEvent) = "RecordCustomRenderGraphPasses";
            inst fn RecordCustomRenderGraphPasses_RenderPassEvent0(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, startInjectionPoint: crate::UnityEngine::Rendering::Universal::RenderPassEvent, endInjectionPoint: crate::UnityEngine::Rendering::Universal::RenderPassEvent) = "RecordCustomRenderGraphPasses";
            inst fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, context: crate::UnityEngine::Rendering::ScriptableRenderContext);
            virtual(12) fn ReleaseRenderTargets();
            static fn SetCameraMatrices_CommandBuffer_ByRefMut0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cameraData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::CameraData>, setInverseMatrices: bool) = "SetCameraMatrices";
            static fn SetCameraMatrices_CommandBuffer_UniversalCameraData1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, setInverseMatrices: bool) = "SetCameraMatrices";
            static fn SetCameraMatrices_RasterCommandBuffer_UniversalCameraData__cordl_bool2(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, setInverseMatrices: bool, isTargetFlipped: bool) = "SetCameraMatrices";
            inst fn SetEditorTarget(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>);
            inst fn SetPerCameraBillboardProperties(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>);
            inst fn SetPerCameraClippingPlaneProperties(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, cameraData: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>>, isTargetFlipped: bool);
            inst fn SetPerCameraShaderVariables(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, cameraTargetSizeCopy: crate::UnityEngine::Vector2Int, isTargetFlipped: bool);
            static fn SetShaderTimeValues(cmd: __il::Gc<crate::UnityEngine::Rendering::IBaseCommandBuffer>, _cordl_time: f32, deltaTime: f32, smoothDeltaTime: f32);
            virtual(5) fn Setup(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            virtual(13) fn SetupCullingParameters(cullingParameters: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableCullingParameters>, cameraData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::CameraData>);
            virtual(6) fn SetupLights(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            inst fn SetupRenderGraphCameraProperties(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, target: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn SetupRenderPasses(renderingData: __il::ByRef<crate::UnityEngine::Rendering::Universal::RenderingData>);
            static fn SortStable(list: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderPass>>>);
            virtual(7) fn SupportedCameraStackingTypes() -> i32;
            virtual(10) fn SupportsCameraNormals() -> bool;
            virtual(9) fn SupportsCameraOpaque() -> bool;
            inst fn SupportsCameraStackingType(cameraRenderType: crate::UnityEngine::Rendering::Universal::CameraRenderType) -> bool;
            virtual(8) fn SupportsMotionVectors() -> bool;
            virtual(19) fn SwapColorBuffer(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn _ctor(data: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRendererData>) = ".ctor";
            inst fn get_DebugHandler() -> __il::Gc<crate::UnityEngine::Rendering::Universal::DebugHandler>;
            inst fn get_activeRenderPassQueue() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderPass>>>;
            inst fn get_cameraColorTarget() -> crate::UnityEngine::Rendering::RenderTargetIdentifier;
            inst fn get_cameraColorTargetHandle() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn get_cameraDepth() -> crate::UnityEngine::Rendering::RenderTargetIdentifier;
            inst fn get_cameraDepthTargetHandle() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn get_frameData() -> __il::Gc<crate::UnityEngine::Rendering::ContextContainer>;
            inst fn get_profilingExecute() -> __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>;
            inst fn get_rendererFeatures() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature>>>;
            inst fn get_stripAdditionalLightOffVariants() -> bool;
            inst fn get_stripShadowsOffVariants() -> bool;
            inst fn get_supportedRenderingFeatures() -> __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer_RenderingFeatures>;
            virtual(22) fn get_supportsGPUOcclusion() -> bool;
            virtual(21) fn get_supportsNativeRenderPassRendergraphCompiler() -> bool;
            inst fn get_unsupportedGraphicsDeviceTypes() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::GraphicsDeviceType>>;
            inst fn get_useDepthPriming() -> bool;
            inst fn set_cameraColorTargetHandle(value: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            inst fn set_cameraDepthTargetHandle(value: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            inst fn set_profilingExecute(value: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>);
            inst fn set_stripAdditionalLightOffVariants(value: bool);
            inst fn set_stripShadowsOffVariants(value: bool);
            inst fn set_supportedRenderingFeatures(value: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer_RenderingFeatures>);
            inst fn set_unsupportedGraphicsDeviceTypes(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::GraphicsDeviceType>>);
            inst fn set_useDepthPriming(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ScriptableRenderer+BeginXRPassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScriptableRenderer/BeginXRPassData", feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+BeginXRPassData")]
    class ScriptableRenderer_BeginXRPassData: __il::Il2CppObject {
        fields {
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScriptableRenderer+DrawGizmosPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScriptableRenderer/DrawGizmosPassData", feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+DrawGizmosPassData")]
    class ScriptableRenderer_DrawGizmosPassData: __il::Il2CppObject {
        fields {
            pub gizmoRenderList: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
            pub color: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub depth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScriptableRenderer+DrawWireOverlayPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScriptableRenderer/DrawWireOverlayPassData", feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+DrawWireOverlayPassData")]
    class ScriptableRenderer_DrawWireOverlayPassData: __il::Il2CppObject {
        fields {
            pub wireOverlayList: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ScriptableRenderer+DummyData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScriptableRenderer/DummyData", feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+DummyData")]
    class ScriptableRenderer_DummyData: __il::Il2CppObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ScriptableRenderer+EndXRPassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScriptableRenderer/EndXRPassData", feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+EndXRPassData")]
    class ScriptableRenderer_EndXRPassData: __il::Il2CppObject {
        fields {
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ScriptableRenderer+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScriptableRenderer/PassData", feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+PassData")]
    class ScriptableRenderer_PassData: __il::Il2CppObject {
        fields {
            pub renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>,
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
            pub target: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub cameraTargetSizeCopy: crate::UnityEngine::Vector2Int,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ScriptableRenderer+Profiling")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScriptableRenderer/Profiling", feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+Profiling")]
    class ScriptableRenderer_Profiling: __il::Il2CppObject {
        consts {
            k_Name: &'static str = "ScriptableRenderer";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ScriptableRenderer+RenderBlocks")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScriptableRenderer/RenderBlocks", feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+RenderBlocks")]
    struct ScriptableRenderer_RenderBlocks {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_BlockEventLimits: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::Universal::RenderPassEvent>,
            pub m_BlockRanges: crate::Unity::Collections::NativeArray_1<i32>,
            pub m_BlockRangeLengths: crate::Unity::Collections::NativeArray_1<i32>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+RenderBlocks+BlockRange")]
            pub BlockRange = crate::UnityEngine::Rendering::Universal::ScriptableRenderer_RenderBlocks_BlockRange;
        }
        methods {
            inst fn Dispose();
            inst fn FillBlockRanges(activeRenderPassQueue: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderPass>>>);
            inst fn GetLength(index: i32) -> i32;
            inst fn GetRange(index: i32) -> crate::UnityEngine::Rendering::Universal::ScriptableRenderer_RenderBlocks_BlockRange;
            inst fn _ctor(activeRenderPassQueue: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderPass>>>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScriptableRenderer+RenderBlocks+BlockRange"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScriptableRenderer/RenderBlocks/BlockRange", feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+RenderBlocks+BlockRange")]
    struct ScriptableRenderer_RenderBlocks_BlockRange {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Current: i32,
            pub m_End: i32,
        }
        methods {
            inst fn Dispose();
            inst fn GetEnumerator() -> crate::UnityEngine::Rendering::Universal::ScriptableRenderer_RenderBlocks_BlockRange;
            inst fn MoveNext() -> bool;
            inst fn _ctor(begin: i32, end: i32) = ".ctor";
            inst fn get_Current() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ScriptableRenderer+RenderPassBlock")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScriptableRenderer/RenderPassBlock", feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+RenderPassBlock")]
    class ScriptableRenderer_RenderPassBlock: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ScriptableRenderer+RenderingFeatures")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScriptableRenderer/RenderingFeatures", feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+RenderingFeatures")]
    class ScriptableRenderer_RenderingFeatures: __il::Il2CppObject {
        fields {
            pub _cameraStacking_k__BackingField: bool,
            pub _msaa_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_cameraStacking() -> bool;
            inst fn get_msaa() -> bool;
            inst fn set_cameraStacking(value: bool);
            inst fn set_msaa(value: bool);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScriptableRenderer+VFXProcessCameraPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScriptableRenderer/VFXProcessCameraPassData", feature = "UnityEngine+Rendering+Universal+ScriptableRenderer+VFXProcessCameraPassData")]
    class ScriptableRenderer_VFXProcessCameraPassData: __il::Il2CppObject {
        fields {
            pub renderingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>,
            pub camera: __il::Gc<crate::UnityEngine::Camera>,
            pub cameraXRSettings: crate::UnityEngine::VFX::VFXCameraXRSettings,
            pub xrPass: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
