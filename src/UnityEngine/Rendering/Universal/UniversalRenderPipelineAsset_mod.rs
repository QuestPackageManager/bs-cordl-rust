use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipelineAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipelineAsset", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipelineAsset")]
    class UniversalRenderPipelineAsset: crate::UnityEngine::Rendering::RenderPipelineAsset_1<__il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipeline>>, marker = UnityObject {
        implements {
            __il::Gc<__il::Il2CppObject>,
            crate::UnityEngine::ISerializationCallbackReceiver,
            crate::UnityEngine::Rendering::IProbeVolumeEnabledRenderPipeline,
            crate::UnityEngine::Rendering::ISTPEnabledRenderPipeline,
            crate::UnityEngine::Rendering::RenderGraphModule::IRenderGraphEnabledRenderPipeline,
        }
        fields {
            pub m_DefaultShader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_Renderers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>>>,
            pub k_AssetVersion: i32,
            pub k_AssetPreviousVersion: i32,
            pub m_RendererType: crate::UnityEngine::Rendering::Universal::RendererType,
            pub m_RendererData: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRendererData>,
            pub m_RendererDataList: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRendererData>>>,
            pub m_DefaultRendererIndex: i32,
            pub m_RequireDepthTexture: bool,
            pub m_RequireOpaqueTexture: bool,
            pub m_OpaqueDownsampling: crate::UnityEngine::Rendering::Universal::Downsampling,
            pub m_SupportsTerrainHoles: bool,
            pub m_SupportsHDR: bool,
            pub m_HDRColorBufferPrecision: crate::UnityEngine::Rendering::Universal::HDRColorBufferPrecision,
            pub m_MSAA: crate::UnityEngine::Rendering::Universal::MsaaQuality,
            pub m_RenderScale: f32,
            pub m_UpscalingFilter: crate::UnityEngine::Rendering::Universal::UpscalingFilterSelection,
            pub m_FsrOverrideSharpness: bool,
            pub m_FsrSharpness: f32,
            pub m_EnableLODCrossFade: bool,
            pub m_LODCrossFadeDitheringType: crate::UnityEngine::Rendering::Universal::LODCrossFadeDitheringType,
            pub m_ShEvalMode: crate::UnityEngine::Rendering::Universal::ShEvalMode,
            pub m_LightProbeSystem: crate::UnityEngine::Rendering::Universal::LightProbeSystem,
            pub m_ProbeVolumeMemoryBudget: crate::UnityEngine::Rendering::ProbeVolumeTextureMemoryBudget,
            pub m_ProbeVolumeBlendingMemoryBudget: crate::UnityEngine::Rendering::ProbeVolumeBlendingTextureMemoryBudget,
            pub m_SupportProbeVolumeGPUStreaming: bool,
            pub m_SupportProbeVolumeDiskStreaming: bool,
            pub m_SupportProbeVolumeScenarios: bool,
            pub m_SupportProbeVolumeScenarioBlending: bool,
            pub m_ProbeVolumeSHBands: crate::UnityEngine::Rendering::ProbeVolumeSHBands,
            pub m_MainLightRenderingMode: crate::UnityEngine::Rendering::Universal::LightRenderingMode,
            pub m_MainLightShadowsSupported: bool,
            pub m_MainLightShadowmapResolution: crate::UnityEngine::Rendering::Universal::ShadowResolution,
            pub m_AdditionalLightsRenderingMode: crate::UnityEngine::Rendering::Universal::LightRenderingMode,
            pub m_AdditionalLightsPerObjectLimit: i32,
            pub m_AdditionalLightShadowsSupported: bool,
            pub m_AdditionalLightsShadowmapResolution: crate::UnityEngine::Rendering::Universal::ShadowResolution,
            pub m_AdditionalLightsShadowResolutionTierLow: i32,
            pub m_AdditionalLightsShadowResolutionTierMedium: i32,
            pub m_AdditionalLightsShadowResolutionTierHigh: i32,
            pub m_ReflectionProbeBlending: bool,
            pub m_ReflectionProbeBoxProjection: bool,
            pub m_ReflectionProbeAtlas: bool,
            pub m_ShadowDistance: f32,
            pub m_ShadowCascadeCount: i32,
            pub m_Cascade2Split: f32,
            pub m_Cascade3Split: crate::UnityEngine::Vector2,
            pub m_Cascade4Split: crate::UnityEngine::Vector3,
            pub m_CascadeBorder: f32,
            pub m_ShadowDepthBias: f32,
            pub m_ShadowNormalBias: f32,
            pub m_SoftShadowsSupported: bool,
            pub m_ConservativeEnclosingSphere: bool,
            pub m_NumIterationsEnclosingSphere: i32,
            pub m_SoftShadowQuality: crate::UnityEngine::Rendering::Universal::SoftShadowQuality,
            pub m_AdditionalLightsCookieResolution: crate::UnityEngine::Rendering::Universal::LightCookieResolution,
            pub m_AdditionalLightsCookieFormat: crate::UnityEngine::Rendering::Universal::LightCookieFormat,
            pub m_UseSRPBatcher: bool,
            pub m_SupportsDynamicBatching: bool,
            pub m_MixedLightingSupported: bool,
            pub m_SupportsLightCookies: bool,
            pub m_SupportsLightLayers: bool,
            pub m_DebugLevel: crate::UnityEngine::Rendering::Universal::PipelineDebugLevel,
            pub m_StoreActionsOptimization: crate::UnityEngine::Rendering::Universal::StoreActionsOptimization,
            pub m_UseAdaptivePerformance: bool,
            pub m_ColorGradingMode: crate::UnityEngine::Rendering::Universal::ColorGradingMode,
            pub m_ColorGradingLutSize: i32,
            pub m_AllowPostProcessAlphaOutput: bool,
            pub m_UseFastSRGBLinearConversion: bool,
            pub m_SupportDataDrivenLensFlare: bool,
            pub m_SupportScreenSpaceLensFlare: bool,
            pub m_GPUResidentDrawerMode: crate::UnityEngine::Rendering::GPUResidentDrawerMode,
            pub m_SmallMeshScreenPercentage: f32,
            pub m_GPUResidentDrawerEnableOcclusionCullingInCameras: bool,
            pub m_ShadowType: crate::UnityEngine::Rendering::Universal::ShadowQuality,
            pub m_LocalShadowsSupported: bool,
            pub m_LocalShadowsAtlasResolution: crate::UnityEngine::Rendering::Universal::ShadowResolution,
            pub m_MaxPixelLights: i32,
            pub m_ShadowAtlasResolution: crate::UnityEngine::Rendering::Universal::ShadowResolution,
            pub m_VolumeFrameworkUpdateMode: crate::UnityEngine::Rendering::Universal::VolumeFrameworkUpdateMode,
            pub m_VolumeProfile: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>,
            pub apvScenesData: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeSceneData>,
            pub m_ShaderVariantLogLevel: i32,
            pub m_ShadowCascades: crate::UnityEngine::Rendering::Universal::ShadowCascadesOption,
            pub m_Textures: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineAsset_TextureResources>,
        }
        consts {
            k_LastVersion: i32 = 13i32;
            k_MaxLutSize: i32 = 65i32;
            k_MinLutSize: i32 = 16i32;
            k_ShadowCascadeMaxCount: i32 = 4i32;
            k_ShadowCascadeMinCount: i32 = 1i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalRenderPipelineAsset+Strings")]
            pub Strings = crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineAsset_Strings;
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalRenderPipelineAsset+TextureResources")]
            pub TextureResources = crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineAsset_TextureResources;
        }
        methods {
            virtual(24) fn CreatePipeline() -> __il::Gc<crate::UnityEngine::Rendering::RenderPipeline>;
            inst fn CreateRenderers();
            inst fn DestroyRenderer(renderer: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>>);
            inst fn DestroyRenderers();
            virtual(26) fn EnsureGlobalSettings();
            inst fn GetAdditionalLightsShadowResolution(additionalLightsShadowResolutionTier: i32) -> i32;
            inst fn GetMaterial(materialType: crate::UnityEngine::Rendering::Universal::DefaultMaterialType) -> __il::Gc<crate::UnityEngine::Material>;
            inst fn GetRenderer(index: i32) -> __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>;
            inst fn IsAtLastVersion() -> bool;
            inst fn IsGPUResidentDrawerSupportedBySRP(message: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, severity: __il::ByRefMut<crate::UnityEngine::LogType>) -> bool;
            inst fn LoadBuiltinRendererData(_cordl_type: crate::UnityEngine::Rendering::Universal::RendererType) -> __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRendererData>;
            ctor fn New();
            inst fn OnAfterDeserialize();
            inst fn OnBeforeSerialize();
            virtual(28) fn OnDisable();
            inst fn OnEnableRenderGraphChanged();
            inst fn ShouldUseReflectionProbeAtlasBlending(renderingMode: crate::UnityEngine::Rendering::Universal::RenderingMode) -> bool;
            inst fn ShouldUseReflectionProbeBlending() -> bool;
            inst fn UnityEngine_Rendering_IGPUResidentRenderPipeline_get_gpuResidentDrawerSettings() -> crate::UnityEngine::Rendering::GPUResidentDrawerSettings = "UnityEngine.Rendering.IGPUResidentRenderPipeline.get_gpuResidentDrawerSettings";
            inst fn ValidatePerObjectLights(value: i32) -> i32;
            inst fn ValidateRenderScale(value: f32) -> f32;
            inst fn ValidateRendererData(index: i32) -> bool;
            inst fn ValidateRendererDataList(partial: bool) -> bool;
            inst fn ValidateShadowBias(value: f32) -> f32;
            inst fn _ctor() = ".ctor";
            inst fn get_additionalLightsCookieFormat() -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            inst fn get_additionalLightsCookieResolution() -> crate::UnityEngine::Vector2Int;
            inst fn get_additionalLightsRenderingMode() -> crate::UnityEngine::Rendering::Universal::LightRenderingMode;
            inst fn get_additionalLightsShadowResolutionTierHigh() -> i32;
            inst fn get_additionalLightsShadowResolutionTierLow() -> i32;
            inst fn get_additionalLightsShadowResolutionTierMedium() -> i32;
            inst fn get_additionalLightsShadowmapResolution() -> i32;
            inst fn get_allowPostProcessAlphaOutput() -> bool;
            inst fn get_cascade2Split() -> f32;
            inst fn get_cascade3Split() -> crate::UnityEngine::Vector2;
            inst fn get_cascade4Split() -> crate::UnityEngine::Vector3;
            inst fn get_cascadeBorder() -> f32;
            inst fn get_colorGradingLutSize() -> i32;
            inst fn get_colorGradingMode() -> crate::UnityEngine::Rendering::Universal::ColorGradingMode;
            inst fn get_conservativeEnclosingSphere() -> bool;
            inst fn get_debugLevel() -> crate::UnityEngine::Rendering::Universal::PipelineDebugLevel;
            inst fn get_decalMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            virtual(18) fn get_default2DMaskMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            virtual(17) fn get_default2DMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            virtual(12) fn get_defaultLineMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            virtual(4) fn get_defaultMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            virtual(11) fn get_defaultParticleMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            virtual(19) fn get_defaultShader() -> __il::Gc<crate::UnityEngine::Shader>;
            virtual(13) fn get_defaultTerrainMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_enableLODCrossFade() -> bool;
            inst fn get_enableRenderGraph() -> bool;
            inst fn get_fsrOverrideSharpness() -> bool;
            inst fn get_fsrSharpness() -> f32;
            inst fn get_gpuResidentDrawerEnableOcclusionCullingInCameras() -> bool;
            inst fn get_gpuResidentDrawerMode() -> crate::UnityEngine::Rendering::GPUResidentDrawerMode;
            inst fn get_hdrColorBufferPrecision() -> crate::UnityEngine::Rendering::Universal::HDRColorBufferPrecision;
            inst fn get_intermediateTextureMode() -> crate::UnityEngine::Rendering::Universal::IntermediateTextureMode;
            inst fn get_isImmediateModeSupported() -> bool;
            inst fn get_isStpUsed() -> bool;
            inst fn get_lightLayerMaskNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_lightProbeSystem() -> crate::UnityEngine::Rendering::Universal::LightProbeSystem;
            inst fn get_lodCrossFadeDitheringType() -> crate::UnityEngine::Rendering::Universal::LODCrossFadeDitheringType;
            inst fn get_mainLightRenderingMode() -> crate::UnityEngine::Rendering::Universal::LightRenderingMode;
            inst fn get_mainLightShadowmapResolution() -> i32;
            inst fn get_maxAdditionalLightsCount() -> i32;
            inst fn get_maxSHBands() -> crate::UnityEngine::Rendering::ProbeVolumeSHBands;
            inst fn get_msaaSampleCount() -> i32;
            inst fn get_numIterationsEnclosingSphere() -> i32;
            inst fn get_opaqueDownsampling() -> crate::UnityEngine::Rendering::Universal::Downsampling;
            virtual(32) fn get_prefixedRenderingLayerMaskNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_probeVolumeBlendingMemoryBudget() -> crate::UnityEngine::Rendering::ProbeVolumeBlendingTextureMemoryBudget;
            inst fn get_probeVolumeMemoryBudget() -> crate::UnityEngine::Rendering::ProbeVolumeTextureMemoryBudget;
            inst fn get_probeVolumeSHBands() -> crate::UnityEngine::Rendering::ProbeVolumeSHBands;
            inst fn get_probeVolumeSceneData() -> __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeSceneData>;
            inst fn get_reflectionProbeAtlas() -> bool;
            inst fn get_reflectionProbeBlending() -> bool;
            inst fn get_reflectionProbeBoxProjection() -> bool;
            virtual(23) fn get_renderPipelineShaderTag() -> __il::Gc<__il::Il2CppString>;
            inst fn get_renderScale() -> f32;
            inst fn get_rendererDataList() -> crate::System::ReadOnlySpan_1<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRendererData>>;
            inst fn get_rendererIndexList() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn get_renderers() -> crate::System::ReadOnlySpan_1<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>>;
            virtual(31) fn get_renderingLayerMaskNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            virtual(29) fn get_requiresCompatibleRenderPipelineGlobalSettings() -> bool;
            inst fn get_scriptableRenderer() -> __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>;
            inst fn get_scriptableRendererData() -> __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRendererData>;
            inst fn get_shEvalMode() -> crate::UnityEngine::Rendering::Universal::ShEvalMode;
            inst fn get_shaderVariantLogLevel() -> crate::UnityEngine::Rendering::Universal::ShaderVariantLogLevel;
            inst fn get_shadowCascadeCount() -> i32;
            inst fn get_shadowCascadeOption() -> crate::UnityEngine::Rendering::Universal::ShadowCascadesOption;
            inst fn get_shadowDepthBias() -> f32;
            inst fn get_shadowDistance() -> f32;
            inst fn get_shadowNormalBias() -> f32;
            inst fn get_smallMeshScreenPercentage() -> f32;
            inst fn get_softShadowQuality() -> crate::UnityEngine::Rendering::Universal::SoftShadowQuality;
            inst fn get_storeActionsOptimization() -> crate::UnityEngine::Rendering::Universal::StoreActionsOptimization;
            inst fn get_supportDataDrivenLensFlare() -> bool;
            inst fn get_supportProbeVolume() -> bool;
            inst fn get_supportProbeVolumeDiskStreaming() -> bool;
            inst fn get_supportProbeVolumeGPUStreaming() -> bool;
            inst fn get_supportProbeVolumeScenarioBlending() -> bool;
            inst fn get_supportProbeVolumeScenarios() -> bool;
            inst fn get_supportProbeVolumeStreaming() -> bool;
            inst fn get_supportScreenSpaceLensFlare() -> bool;
            inst fn get_supportsAdditionalLightShadows() -> bool;
            inst fn get_supportsCameraDepthTexture() -> bool;
            inst fn get_supportsCameraOpaqueTexture() -> bool;
            inst fn get_supportsDynamicBatching() -> bool;
            inst fn get_supportsHDR() -> bool;
            inst fn get_supportsLightCookies() -> bool;
            inst fn get_supportsLightLayers() -> bool;
            inst fn get_supportsMainLightShadows() -> bool;
            inst fn get_supportsMixedLighting() -> bool;
            inst fn get_supportsSoftShadows() -> bool;
            inst fn get_supportsTerrainHoles() -> bool;
            virtual(10) fn get_terrainDetailGrassBillboardShader() -> __il::Gc<crate::UnityEngine::Shader>;
            virtual(9) fn get_terrainDetailGrassShader() -> __il::Gc<crate::UnityEngine::Shader>;
            virtual(8) fn get_terrainDetailLitShader() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_textures() -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineAsset_TextureResources>;
            inst fn get_upscalerName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_upscalingFilter() -> crate::UnityEngine::Rendering::Universal::UpscalingFilterSelection;
            inst fn get_useAdaptivePerformance() -> bool;
            inst fn get_useFastSRGBLinearConversion() -> bool;
            inst fn get_useRenderingLayers() -> bool;
            inst fn get_useSRPBatcher() -> bool;
            inst fn get_volumeFrameworkUpdateMode() -> crate::UnityEngine::Rendering::Universal::VolumeFrameworkUpdateMode;
            inst fn get_volumeProfile() -> __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>;
            inst fn set_additionalLightsRenderingMode(value: crate::UnityEngine::Rendering::Universal::LightRenderingMode);
            inst fn set_additionalLightsShadowResolutionTierHigh(value: i32);
            inst fn set_additionalLightsShadowResolutionTierLow(value: i32);
            inst fn set_additionalLightsShadowResolutionTierMedium(value: i32);
            inst fn set_additionalLightsShadowmapResolution(value: i32);
            inst fn set_cascade2Split(value: f32);
            inst fn set_cascade3Split(value: crate::UnityEngine::Vector2);
            inst fn set_cascade4Split(value: crate::UnityEngine::Vector3);
            inst fn set_cascadeBorder(value: f32);
            inst fn set_colorGradingLutSize(value: i32);
            inst fn set_colorGradingMode(value: crate::UnityEngine::Rendering::Universal::ColorGradingMode);
            inst fn set_conservativeEnclosingSphere(value: bool);
            inst fn set_fsrOverrideSharpness(value: bool);
            inst fn set_fsrSharpness(value: f32);
            inst fn set_gpuResidentDrawerEnableOcclusionCullingInCameras(value: bool);
            inst fn set_gpuResidentDrawerMode(value: crate::UnityEngine::Rendering::GPUResidentDrawerMode);
            inst fn set_hdrColorBufferPrecision(value: crate::UnityEngine::Rendering::Universal::HDRColorBufferPrecision);
            inst fn set_intermediateTextureMode(value: crate::UnityEngine::Rendering::Universal::IntermediateTextureMode);
            inst fn set_lightProbeSystem(value: crate::UnityEngine::Rendering::Universal::LightProbeSystem);
            inst fn set_mainLightRenderingMode(value: crate::UnityEngine::Rendering::Universal::LightRenderingMode);
            inst fn set_mainLightShadowmapResolution(value: i32);
            inst fn set_maxAdditionalLightsCount(value: i32);
            inst fn set_msaaSampleCount(value: i32);
            inst fn set_numIterationsEnclosingSphere(value: i32);
            inst fn set_probeVolumeBlendingMemoryBudget(value: crate::UnityEngine::Rendering::ProbeVolumeBlendingTextureMemoryBudget);
            inst fn set_probeVolumeMemoryBudget(value: crate::UnityEngine::Rendering::ProbeVolumeTextureMemoryBudget);
            inst fn set_probeVolumeSHBands(value: crate::UnityEngine::Rendering::ProbeVolumeSHBands);
            inst fn set_reflectionProbeAtlas(value: bool);
            inst fn set_reflectionProbeBlending(value: bool);
            inst fn set_reflectionProbeBoxProjection(value: bool);
            inst fn set_renderScale(value: f32);
            inst fn set_shEvalMode(value: crate::UnityEngine::Rendering::Universal::ShEvalMode);
            inst fn set_shaderVariantLogLevel(value: crate::UnityEngine::Rendering::Universal::ShaderVariantLogLevel);
            inst fn set_shadowCascadeCount(value: i32);
            inst fn set_shadowCascadeOption(value: crate::UnityEngine::Rendering::Universal::ShadowCascadesOption);
            inst fn set_shadowDepthBias(value: f32);
            inst fn set_shadowDistance(value: f32);
            inst fn set_shadowNormalBias(value: f32);
            inst fn set_smallMeshScreenPercentage(value: f32);
            inst fn set_softShadowQuality(value: crate::UnityEngine::Rendering::Universal::SoftShadowQuality);
            inst fn set_storeActionsOptimization(value: crate::UnityEngine::Rendering::Universal::StoreActionsOptimization);
            inst fn set_supportProbeVolumeDiskStreaming(value: bool);
            inst fn set_supportProbeVolumeGPUStreaming(value: bool);
            inst fn set_supportProbeVolumeScenarioBlending(value: bool);
            inst fn set_supportProbeVolumeScenarios(value: bool);
            inst fn set_supportProbeVolumeStreaming(value: bool);
            inst fn set_supportsAdditionalLightShadows(value: bool);
            inst fn set_supportsCameraDepthTexture(value: bool);
            inst fn set_supportsCameraOpaqueTexture(value: bool);
            inst fn set_supportsDynamicBatching(value: bool);
            inst fn set_supportsHDR(value: bool);
            inst fn set_supportsMainLightShadows(value: bool);
            inst fn set_supportsSoftShadows(value: bool);
            inst fn set_upscalingFilter(value: crate::UnityEngine::Rendering::Universal::UpscalingFilterSelection);
            inst fn set_useAdaptivePerformance(value: bool);
            inst fn set_useSRPBatcher(value: bool);
            inst fn set_volumeProfile(value: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipelineAsset+Strings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipelineAsset/Strings", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipelineAsset+Strings")]
    class UniversalRenderPipelineAsset_Strings: __il::Il2CppObject {}
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipelineAsset+TextureResources"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipelineAsset/TextureResources", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipelineAsset+TextureResources")]
    class UniversalRenderPipelineAsset_TextureResources: __il::Il2CppObject {
        fields {
            pub blueNoise64LTex: __il::Gc<crate::UnityEngine::Texture2D>,
            pub bayerMatrixTex: __il::Gc<crate::UnityEngine::Texture2D>,
        }
        methods {
            inst fn NeedsReload() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
