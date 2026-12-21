use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipeline")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipeline", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipeline")]
    class UniversalRenderPipeline: crate::UnityEngine::Rendering::RenderPipeline {
        fields {
            pub m_DebugDisplaySettingsUI: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsUI>,
            pub m_GlobalSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineGlobalSettings>,
            pub _runtimeTextures_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineRuntimeTextures>,
            pub apvIsEnabled: bool,
            pub pipelineAsset: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineAsset>,
            pub enableHDROutputOnce: bool,
            pub warnedRuntimeSwitchHDROutputToSDROutput: bool,
            pub cameraComparison: __il::Gc<crate::System::Comparison_1<__il::Gc<crate::UnityEngine::Camera>>>,
        }
        consts {
            k_DefaultRenderingLayerMask: i32 = 1i32;
            k_ShaderTagName: &'static str = "UniversalPipeline";
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalRenderPipeline+CameraMetadataCache")]
            pub CameraMetadataCache = crate::UnityEngine::Rendering::Universal::UniversalRenderPipeline_CameraMetadataCache;
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalRenderPipeline+CameraRenderingScope")]
            pub CameraRenderingScope = crate::UnityEngine::Rendering::Universal::UniversalRenderPipeline_CameraRenderingScope;
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalRenderPipeline+ContextRenderingScope")]
            pub ContextRenderingScope = crate::UnityEngine::Rendering::Universal::UniversalRenderPipeline_ContextRenderingScope;
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalRenderPipeline+Profiling")]
            pub Profiling = crate::UnityEngine::Rendering::Universal::UniversalRenderPipeline_Profiling;
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalRenderPipeline+SingleCameraRequest")]
            pub SingleCameraRequest = crate::UnityEngine::Rendering::Universal::UniversalRenderPipeline_SingleCameraRequest;
        }
        methods {
            static fn AdjustUIOverlayOwnership(cameraCount: i32);
            static fn ApplyAdaptivePerformance_ContextContainer1(frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>) = "ApplyAdaptivePerformance";
            static fn ApplyAdaptivePerformance_UniversalCameraData0(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>) = "ApplyAdaptivePerformance";
            static fn ApplyTaaRenderingDebugOverrides(taaSettings: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::TemporalAA_Settings>);
            static fn BuildAdditionalLightsShadowAtlasLayout(lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>) -> crate::UnityEngine::Rendering::Universal::AdditionalLightsShadowAtlasLayout;
            static fn CheckAndApplyDebugSettings(renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            static fn CheckPostProcessForDepth_1() -> bool = "CheckPostProcessForDepth";
            static fn CheckPostProcessForDepth_UniversalCameraData0(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>) -> bool = "CheckPostProcessForDepth";
            static fn CreateCameraData(frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, camera: __il::Gc<crate::UnityEngine::Camera>, additionalCameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalAdditionalCameraData>) -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>;
            static fn CreateCullContextData(frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, context: crate::UnityEngine::Rendering::ScriptableRenderContext) -> __il::Gc<crate::UnityEngine::Rendering::Universal::CullContextData>;
            static fn CreateLightData(frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, settings: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineAsset>, visibleLights: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::VisibleLight>, renderingMode: crate::System::Nullable_1<crate::UnityEngine::Rendering::Universal::RenderingMode>) -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>;
            static fn CreatePostProcessingData(frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, settings: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineAsset>) -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalPostProcessingData>;
            static fn CreateRenderTextureDescriptor(camera: __il::Gc<crate::UnityEngine::Camera>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, isHdrEnabled: bool, requestHDRColorBufferPrecision: crate::UnityEngine::Rendering::Universal::HDRColorBufferPrecision, msaaSamples: i32, needsAlpha: bool, requiresOpaqueTexture: bool) -> crate::UnityEngine::RenderTextureDescriptor;
            static fn CreateRenderingData(frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, settings: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineAsset>, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, renderingMode: crate::System::Nullable_1<crate::UnityEngine::Rendering::Universal::RenderingMode>, renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>) -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>;
            static fn CreateShadowAtlasAndCullShadowCasters(lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, cullResults: __il::ByRefMut<crate::UnityEngine::Rendering::CullingResults>, context: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableRenderContext>);
            static fn CreateShadowData(frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, urpAsset: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineAsset>, renderingMode: crate::System::Nullable_1<crate::UnityEngine::Rendering::Universal::RenderingMode>) -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>;
            static fn CreateUniversalResourceData(frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>) -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>;
            virtual(8) fn Dispose(disposing: bool);
            inst fn DisposeAdditionalCameraData();
            static fn GetBrightestDirectionalLightIndex(settings: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineAsset>, visibleLights: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::VisibleLight>) -> i32;
            static fn GetHDROutputGradingParameters(tonemapping: __il::Gc<crate::UnityEngine::Rendering::Universal::Tonemapping>, hdrOutputParameters: __il::ByRefMut<crate::UnityEngine::Vector4>);
            static fn GetHDROutputLuminanceParameters(hdrDisplayInformation: crate::UnityEngine::Rendering::HDROutputUtils_HDRDisplayInformation, hdrDisplayColorGamut: crate::UnityEngine::ColorGamut, tonemapping: __il::Gc<crate::UnityEngine::Rendering::Universal::Tonemapping>, hdrOutputParameters: __il::ByRefMut<crate::UnityEngine::Vector4>);
            inst fn GetLastBaseCameraIndex(cameras: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>) -> i32;
            static fn GetLightAttenuationAndSpotDirection(lightType: crate::UnityEngine::LightType, lightRange: f32, lightLocalToWorldMatrix: crate::UnityEngine::Matrix4x4, spotAngle: f32, innerSpotAngle: crate::System::Nullable_1<f32>, lightAttenuation: __il::ByRefMut<crate::UnityEngine::Vector4>, lightSpotDir: __il::ByRefMut<crate::UnityEngine::Vector4>);
            static fn GetMainLightCascadeSplit(mainLightShadowCascadesCount: i32, urpAsset: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineAsset>) -> crate::UnityEngine::Vector3;
            static fn GetMainLightIndex(settings: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineAsset>, visibleLights: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::VisibleLight>) -> i32;
            static fn GetPerObjectLightFlags(universalLightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, settings: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineAsset>, renderingMode: crate::System::Nullable_1<crate::UnityEngine::Rendering::Universal::RenderingMode>) -> crate::UnityEngine::Rendering::PerObjectData;
            static fn GetPunctualLightDistanceAttenuation(lightRange: f32, lightAttenuation: __il::ByRefMut<crate::UnityEngine::Vector4>);
            static fn GetRenderer(camera: __il::Gc<crate::UnityEngine::Camera>, additionalCameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalAdditionalCameraData>) -> __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>;
            static fn GetSpotAngleAttenuation(spotAngle: f32, innerSpotAngle: crate::System::Nullable_1<f32>, lightAttenuation: __il::ByRefMut<crate::UnityEngine::Vector4>);
            static fn GetSpotDirection(lightLocalToWorldMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, lightSpotDir: __il::ByRefMut<crate::UnityEngine::Vector4>);
            static fn HDROutputForAnyDisplayIsActive() -> bool;
            static fn HDROutputForMainDisplayIsActive() -> bool;
            static fn InitializeAdditionalCameraData(camera: __il::Gc<crate::UnityEngine::Camera>, additionalCameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalAdditionalCameraData>, resolveFinalTarget: bool, isLastBaseCamera: bool, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>);
            static fn InitializeLightConstants_Common(lights: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::VisibleLight>, lightIndex: i32, lightPos: __il::ByRefMut<crate::UnityEngine::Vector4>, lightColor: __il::ByRefMut<crate::UnityEngine::Vector4>, lightAttenuation: __il::ByRefMut<crate::UnityEngine::Vector4>, lightSpotDir: __il::ByRefMut<crate::UnityEngine::Vector4>, lightOcclusionProbeChannel: __il::ByRefMut<crate::UnityEngine::Vector4>);
            static fn InitializeMainLightShadowResolution(shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>);
            static fn InitializeScaledDimensions(camera: __il::Gc<crate::UnityEngine::Camera>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>);
            static fn InitializeStackedCameraData(baseCamera: __il::Gc<crate::UnityEngine::Camera>, baseAdditionalCameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalAdditionalCameraData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>);
            static fn IsGameCamera(camera: __il::Gc<crate::UnityEngine::Camera>) -> bool;
            virtual(6) fn IsRenderRequestSupported<RequestData>(camera: __il::Gc<crate::UnityEngine::Camera>, data: RequestData) -> bool;
            static fn MakeRenderTextureGraphicsFormat(isHdrEnabled: bool, requestHDRColorBufferPrecision: crate::UnityEngine::Rendering::Universal::HDRColorBufferPrecision, needsAlpha: bool) -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            static fn MakeUnormRenderTextureGraphicsFormat() -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            ctor fn New(asset: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineAsset>);
            virtual(5) fn ProcessRenderRequests<RequestData>(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::Gc<crate::UnityEngine::Camera>, renderRequest: RequestData);
            static fn RecordAndExecuteRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, camera: __il::Gc<crate::UnityEngine::Camera>, uvOriginStrategy: crate::UnityEngine::Rendering::RenderGraphModule::RenderTextureUVOriginStrategy);
            virtual(7) fn Render(renderContext: crate::UnityEngine::Rendering::ScriptableRenderContext, cameras: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>);
            static fn RenderCameraStack(context: crate::UnityEngine::Rendering::ScriptableRenderContext, baseCamera: __il::Gc<crate::UnityEngine::Camera>, isLastBaseCamera: bool);
            static fn RenderSingleCameraInternal_ByRefMut__cordl_bool1(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::Gc<crate::UnityEngine::Camera>, additionalCameraData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::UniversalAdditionalCameraData>>, isLastBaseCamera: bool) = "RenderSingleCameraInternal";
            static fn RenderSingleCameraInternal__cordl_bool0(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::Gc<crate::UnityEngine::Camera>, isLastBaseCamera: bool) = "RenderSingleCameraInternal";
            static fn RenderSingleCamera_Camera0(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::Gc<crate::UnityEngine::Camera>) = "RenderSingleCamera";
            static fn RenderSingleCamera_UniversalCameraData1(context: crate::UnityEngine::Rendering::ScriptableRenderContext, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>) = "RenderSingleCamera";
            static fn ResolveUpscalingFilterSelection(imageSize: crate::UnityEngine::Vector2, renderScale: f32, selection: crate::UnityEngine::Rendering::Universal::UpscalingFilterSelection, enableRenderGraph: bool) -> crate::UnityEngine::Rendering::Universal::ImageUpscalingFilter;
            inst fn SetHDRState(cameras: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>);
            static fn SetSupportedRenderingFeatures(pipelineAsset: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineAsset>);
            static fn SetupPerCameraShaderConstants(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn SetupPerFrameShaderConstants();
            static fn SetupScreenMSAASamplesState(cameraCount: i32);
            inst fn SortCameras(cameras: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryGetCullingParameters(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, cullingParams: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableCullingParameters>) -> bool;
            static fn UpdateCameraData(baseCameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, xr: __il::ByRef<__il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>>);
            static fn UpdateCameraStereoMatrices(camera: __il::Gc<crate::UnityEngine::Camera>, xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>);
            static fn UpdateTemporalAAData(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, additionalCameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalAdditionalCameraData>);
            static fn UpdateTemporalAATargets(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>);
            static fn UpdateVolumeFramework(camera: __il::Gc<crate::UnityEngine::Camera>, additionalCameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalAdditionalCameraData>);
            inst fn _ctor(asset: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineAsset>) = ".ctor";
            static fn get_asset() -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineAsset>;
            static fn get_canOptimizeScreenMSAASamples() -> bool;
            virtual(9) fn get_defaultSettings() -> __il::Gc<crate::UnityEngine::Rendering::RenderPipelineGlobalSettings>;
            static fn get_lightsPerTile() -> i32;
            static fn get_maxNumIterationsEnclosingSphere() -> i32;
            static fn get_maxPerObjectLights() -> i32;
            static fn get_maxRenderScale() -> f32;
            static fn get_maxShadowBias() -> f32;
            static fn get_maxTileWords() -> i32;
            static fn get_maxVisibleAdditionalLights() -> i32;
            static fn get_maxVisibleReflectionProbes() -> i32;
            static fn get_maxZBinWords() -> i32;
            static fn get_minRenderScale() -> f32;
            static fn get_renderTextureUVOriginStrategy() -> crate::UnityEngine::Rendering::RenderGraphModule::RenderTextureUVOriginStrategy;
            inst fn get_runtimeTextures() -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineRuntimeTextures>;
            static fn get_startFrameScreenMSAASamples() -> i32;
            static fn set_canOptimizeScreenMSAASamples(value: bool);
            static fn set_renderTextureUVOriginStrategy(value: crate::UnityEngine::Rendering::RenderGraphModule::RenderTextureUVOriginStrategy);
            inst fn set_runtimeTextures(value: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineRuntimeTextures>);
            static fn set_startFrameScreenMSAASamples(value: i32);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipeline+CameraMetadataCache"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipeline/CameraMetadataCache", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipeline+CameraMetadataCache")]
    class UniversalRenderPipeline_CameraMetadataCache: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalRenderPipeline+CameraMetadataCache+CameraMetadataCacheEntry")]
            pub CameraMetadataCacheEntry = crate::UnityEngine::Rendering::Universal::UniversalRenderPipeline_CameraMetadataCache_CameraMetadataCacheEntry;
        }
        methods {
            static fn GetCached(camera: __il::Gc<crate::UnityEngine::Camera>) -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipeline_CameraMetadataCache_CameraMetadataCacheEntry>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipeline+CameraMetadataCache+CameraMetadataCacheEntry"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipeline/CameraMetadataCache/CameraMetadataCacheEntry", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipeline+CameraMetadataCache+CameraMetadataCacheEntry")]
    class UniversalRenderPipeline_CameraMetadataCache_CameraMetadataCacheEntry: __il::Il2CppObject {
        fields {
            pub sampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipeline+CameraRenderingScope"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipeline/CameraRenderingScope", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipeline+CameraRenderingScope")]
    struct UniversalRenderPipeline_CameraRenderingScope {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Context: crate::UnityEngine::Rendering::ScriptableRenderContext,
            pub m_Camera: __il::Gc<crate::UnityEngine::Camera>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::Gc<crate::UnityEngine::Camera>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipeline+ContextRenderingScope"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipeline/ContextRenderingScope", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipeline+ContextRenderingScope")]
    struct UniversalRenderPipeline_ContextRenderingScope {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Context: crate::UnityEngine::Rendering::ScriptableRenderContext,
            pub m_Cameras: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(context: crate::UnityEngine::Rendering::ScriptableRenderContext, cameras: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipeline+Profiling")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipeline/Profiling", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipeline+Profiling")]
    class UniversalRenderPipeline_Profiling: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalRenderPipeline+Profiling+Pipeline")]
            pub Pipeline = crate::UnityEngine::Rendering::Universal::UniversalRenderPipeline_Profiling_Pipeline;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipeline+Profiling+Pipeline"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipeline/Profiling/Pipeline", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipeline+Profiling+Pipeline")]
    class UniversalRenderPipeline_Profiling_Pipeline: __il::Il2CppObject {
        consts {
            k_Name: &'static str = "UniversalRenderPipeline";
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalRenderPipeline+Profiling+Pipeline+Context")]
            pub Context = crate::UnityEngine::Rendering::Universal::UniversalRenderPipeline_Profiling_Pipeline_Context;
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalRenderPipeline+Profiling+Pipeline+Renderer")]
            pub Renderer = crate::UnityEngine::Rendering::Universal::UniversalRenderPipeline_Profiling_Pipeline_Renderer;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipeline+Profiling+Pipeline+Context"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipeline/Profiling/Pipeline/Context", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipeline+Profiling+Pipeline+Context")]
    class UniversalRenderPipeline_Profiling_Pipeline_Context: __il::Il2CppObject {
        consts {
            k_Name: &'static str = "ScriptableRenderContext";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipeline+Profiling+Pipeline+Renderer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipeline/Profiling/Pipeline/Renderer", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipeline+Profiling+Pipeline+Renderer")]
    class UniversalRenderPipeline_Profiling_Pipeline_Renderer: __il::Il2CppObject {
        consts {
            k_Name: &'static str = "ScriptableRenderer";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipeline+SingleCameraRequest"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipeline/SingleCameraRequest", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipeline+SingleCameraRequest")]
    class UniversalRenderPipeline_SingleCameraRequest: __il::Il2CppObject {
        fields {
            pub destination: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub mipLevel: i32,
            pub face: crate::UnityEngine::CubemapFace,
            pub slice: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
