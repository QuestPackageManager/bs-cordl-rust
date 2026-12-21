use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+DeferredLights")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "DeferredLights", feature = "UnityEngine+Rendering+Universal+Internal+DeferredLights")]
    class DeferredLights: __il::Il2CppObject {
        fields {
            pub _RenderingLayerMaskSize_k__BackingField: crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize,
            pub _UseDecalLayers_k__BackingField: bool,
            pub _UseFramebufferFetch_k__BackingField: bool,
            pub _HasDepthPrepass_k__BackingField: bool,
            pub _HasNormalPrepass_k__BackingField: bool,
            pub _HasRenderingLayerPrepass_k__BackingField: bool,
            pub _AccurateGbufferNormals_k__BackingField: bool,
            pub _MixedLightingSetup_k__BackingField: crate::UnityEngine::Rendering::Universal::MixedLightingSetup,
            pub _UseJobSystem_k__BackingField: bool,
            pub _RenderWidth_k__BackingField: i32,
            pub _RenderHeight_k__BackingField: i32,
            pub _GbufferAttachments_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>,
            pub GbufferRTHandles: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>,
            pub _GbufferTextureHandles_k__BackingField: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>,
            pub _DeferredInputAttachments_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>,
            pub _DeferredInputIsTransient_k__BackingField: __il::Gc<__il::Il2CppArray<bool>>,
            pub _DepthAttachment_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub _DepthCopyTexture_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub _GbufferFormats_k__BackingField: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Experimental::Rendering::GraphicsFormat>>,
            pub _DepthAttachmentHandle_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_stencilVisLights: crate::Unity::Collections::NativeArray_1<u16>,
            pub m_stencilVisLightOffsets: crate::Unity::Collections::NativeArray_1<u16>,
            pub m_AdditionalLightsShadowCasterPass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::AdditionalLightsShadowCasterPass>,
            pub m_SphereMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub m_HemisphereMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub m_FullscreenMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub m_StencilDeferredMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_ClusterDeferredMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_StencilDeferredPasses: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_ClusterDeferredPasses: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_ScreenToWorld: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_ProfilingSamplerDeferredShadingPass: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
            pub m_ProfilingSamplerDeferredStencilPass: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
            pub m_ProfilingSamplerDeferredFogPass: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
            pub m_LightCookieManager: __il::Gc<crate::UnityEngine::Rendering::Universal::LightCookieManager>,
            pub m_UseDeferredPlus: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+DeferredLights+ClusterDeferredPasses")]
            pub ClusterDeferredPasses = crate::UnityEngine::Rendering::Universal::Internal::DeferredLights_ClusterDeferredPasses;
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+DeferredLights+InitParams")]
            pub InitParams = crate::UnityEngine::Rendering::Universal::Internal::DeferredLights_InitParams;
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+DeferredLights+SetupLightPassData")]
            pub SetupLightPassData = crate::UnityEngine::Rendering::Universal::Internal::DeferredLights_SetupLightPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+DeferredLights+ShaderConstants")]
            pub ShaderConstants = crate::UnityEngine::Rendering::Universal::Internal::DeferredLights_ShaderConstants;
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+DeferredLights+StencilDeferredPasses")]
            pub StencilDeferredPasses = crate::UnityEngine::Rendering::Universal::Internal::DeferredLights_StencilDeferredPasses;
        }
        methods {
            static fn CreateFullscreenMesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn CreateGbufferResources();
            inst fn CreateGbufferResourcesRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>);
            static fn CreateHemisphereMesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            static fn CreateSphereMesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn DisableFramebufferFetchInput();
            inst fn ExecuteDeferredPass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>);
            inst fn GetGBufferFormat(index: i32) -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            inst fn GetScreenToWorldMatrix(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>;
            inst fn HasStencilLightsOfType(_cordl_type: crate::UnityEngine::LightType) -> bool;
            inst fn InitClusterDeferredMaterial();
            inst fn InitStencilDeferredMaterial();
            inst fn IsRuntimeSupportedThisFrame() -> bool;
            ctor fn New(initParams: crate::UnityEngine::Rendering::Universal::Internal::DeferredLights_InitParams, useNativeRenderPass: bool);
            inst fn OnCameraCleanup(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            static fn OverwriteStencil_RenderStateBlock_i32_1(block: crate::UnityEngine::Rendering::RenderStateBlock, stencilWriteMask: i32, stencilRef: i32) -> crate::UnityEngine::Rendering::RenderStateBlock = "OverwriteStencil";
            static fn OverwriteStencil_StencilState0(s: crate::UnityEngine::Rendering::StencilState, stencilWriteMask: i32) -> crate::UnityEngine::Rendering::StencilState = "OverwriteStencil";
            inst fn PrecomputeLights(stencilVisLights: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<u16>>, stencilVisLightOffsets: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<u16>>, visibleLights: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::VisibleLight>>, hasAdditionalLights: bool);
            inst fn ReAllocateGBufferIfNeeded(gbufferSlice: crate::UnityEngine::RenderTextureDescriptor, gbufferIndex: i32);
            inst fn ReleaseGbufferResources();
            inst fn RenderClusterLights(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>);
            inst fn RenderFog(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, isOrthographic: bool);
            inst fn RenderSSAOBeforeShading(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>);
            inst fn RenderStencilDirectionalLights(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, stripShadowsOffVariants: bool, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>, visibleLights: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::VisibleLight>, hasAdditionalLightPass: bool, hasLightCookieManager: bool, mainLightIndex: i32);
            inst fn RenderStencilLights(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>, stripShadowsOffVariants: bool);
            inst fn RenderStencilPointLights(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, stripShadowsOffVariants: bool, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>, visibleLights: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::VisibleLight>, hasAdditionalLightPass: bool, hasLightCookieManager: bool);
            inst fn RenderStencilSpotLights(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, stripShadowsOffVariants: bool, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>, visibleLights: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::VisibleLight>, hasAdditionalLightPass: bool, hasLightCookieManager: bool);
            inst fn ResolveMixedLightingMode(lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>);
            inst fn SetAdditionalLightsShadowsKeyword(cmd: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>>, stripShadowsOffVariants: bool, additionalLightShadowsEnabled: bool, hasDeferredShadows: bool, shouldOverride: bool, lastShadowsKeyword: __il::ByRefMut<bool>);
            inst fn SetLightCookiesKeyword(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, visLightIndex: i32, hasLightCookieManager: bool, shouldOverride: bool, lastLightCookieState: __il::ByRefMut<bool>, lastCookieLightIndex: __il::ByRefMut<i32>);
            inst fn SetRenderingLayersMask(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, light: __il::Gc<crate::UnityEngine::Light>, shaderPropertyID: i32);
            inst fn SetSoftShadowsKeyword(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>, light: __il::Gc<crate::UnityEngine::Light>, hasDeferredShadows: bool, shouldOverride: bool, lastHasSoftShadow: __il::ByRefMut<bool>);
            inst fn SetupLights(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, cameraTargetSizeCopy: crate::UnityEngine::Vector2Int, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, isRenderGraph: bool);
            inst fn SetupMainLightConstants(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>);
            inst fn SetupMatrixConstants(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>);
            inst fn SetupRenderGraphLights(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>);
            inst fn SetupShaderLightConstants(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>);
            inst fn Setup_AdditionalLightsShadowCasterPass1(additionalLightsShadowCasterPass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::AdditionalLightsShadowCasterPass>) = "Setup";
            inst fn Setup__cordl_bool__cordl_bool__cordl_bool_RTHandle_RTHandle_RTHandle0(additionalLightsShadowCasterPass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::AdditionalLightsShadowCasterPass>, hasDepthPrepass: bool, hasNormalPrepass: bool, hasRenderingLayerPrepass: bool, depthCopyTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, depthAttachment: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, colorAttachment: __il::Gc<crate::UnityEngine::Rendering::RTHandle>) = "Setup";
            inst fn UpdateDeferredInputAttachments();
            inst fn _ctor(initParams: crate::UnityEngine::Rendering::Universal::Internal::DeferredLights_InitParams, useNativeRenderPass: bool) = ".ctor";
            inst fn get_AccurateGbufferNormals() -> bool;
            inst fn get_DeferredInputAttachments() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>;
            inst fn get_DeferredInputIsTransient() -> __il::Gc<__il::Il2CppArray<bool>>;
            inst fn get_DepthAttachment() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn get_DepthAttachmentHandle() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn get_DepthCopyTexture() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn get_GBufferAlbedoIndex() -> i32;
            inst fn get_GBufferInputAttachmentCount() -> i32;
            inst fn get_GBufferLightingIndex() -> i32;
            inst fn get_GBufferNormalSmoothnessIndex() -> i32;
            inst fn get_GBufferRenderingLayers() -> i32;
            inst fn get_GBufferShadowMask() -> i32;
            inst fn get_GBufferSliceCount() -> i32;
            inst fn get_GBufferSpecularMetallicIndex() -> i32;
            inst fn get_GbufferAttachments() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>;
            inst fn get_GbufferDepthIndex() -> i32;
            inst fn get_GbufferFormats() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Experimental::Rendering::GraphicsFormat>>;
            inst fn get_GbufferTextureHandles() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>;
            inst fn get_HasDepthPrepass() -> bool;
            inst fn get_HasNormalPrepass() -> bool;
            inst fn get_HasRenderingLayerPrepass() -> bool;
            inst fn get_MixedLightingSetup() -> crate::UnityEngine::Rendering::Universal::MixedLightingSetup;
            inst fn get_RenderHeight() -> i32;
            inst fn get_RenderWidth() -> i32;
            inst fn get_RenderingLayerMaskSize() -> crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize;
            inst fn get_UseDecalLayers() -> bool;
            inst fn get_UseFramebufferFetch() -> bool;
            inst fn get_UseJobSystem() -> bool;
            inst fn get_UseLightLayers() -> bool;
            inst fn get_UseRenderingLayers() -> bool;
            inst fn get_UseShadowMask() -> bool;
            inst fn set_AccurateGbufferNormals(value: bool);
            inst fn set_DeferredInputAttachments(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>);
            inst fn set_DeferredInputIsTransient(value: __il::Gc<__il::Il2CppArray<bool>>);
            inst fn set_DepthAttachment(value: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            inst fn set_DepthAttachmentHandle(value: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            inst fn set_DepthCopyTexture(value: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            inst fn set_GbufferAttachments(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>);
            inst fn set_GbufferFormats(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Experimental::Rendering::GraphicsFormat>>);
            inst fn set_GbufferTextureHandles(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>);
            inst fn set_HasDepthPrepass(value: bool);
            inst fn set_HasNormalPrepass(value: bool);
            inst fn set_HasRenderingLayerPrepass(value: bool);
            inst fn set_MixedLightingSetup(value: crate::UnityEngine::Rendering::Universal::MixedLightingSetup);
            inst fn set_RenderHeight(value: i32);
            inst fn set_RenderWidth(value: i32);
            inst fn set_RenderingLayerMaskSize(value: crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize);
            inst fn set_UseDecalLayers(value: bool);
            inst fn set_UseFramebufferFetch(value: bool);
            inst fn set_UseJobSystem(value: bool);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+DeferredLights+ClusterDeferredPasses"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "DeferredLights/ClusterDeferredPasses")]
    enum DeferredLights_ClusterDeferredPasses: i32 {
        ClusteredLightsLit = 0i32,
        ClusteredLightsSimpleLit = 1i32,
        Fog = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+DeferredLights+InitParams")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "DeferredLights/InitParams", feature = "UnityEngine+Rendering+Universal+Internal+DeferredLights+InitParams")]
    struct DeferredLights_InitParams {
        fields {
            pub stencilDeferredMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub clusterDeferredMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub lightCookieManager: __il::Gc<crate::UnityEngine::Rendering::Universal::LightCookieManager>,
            pub deferredPlus: bool,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+DeferredLights+SetupLightPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "DeferredLights/SetupLightPassData", feature = "UnityEngine+Rendering+Universal+Internal+DeferredLights+SetupLightPassData")]
    class DeferredLights_SetupLightPassData: __il::Il2CppObject {
        fields {
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
            pub lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>,
            pub deferredLights: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DeferredLights>,
            pub cameraTargetSizeCopy: crate::UnityEngine::Vector2Int,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+DeferredLights+ShaderConstants"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "DeferredLights/ShaderConstants", feature = "UnityEngine+Rendering+Universal+Internal+DeferredLights+ShaderConstants")]
    class DeferredLights_ShaderConstants: __il::Il2CppObject {}
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+DeferredLights+StencilDeferredPasses"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "DeferredLights/StencilDeferredPasses")]
    enum DeferredLights_StencilDeferredPasses: i32 {
        DirectionalLit = 3i32,
        DirectionalSimpleLit = 4i32,
        Fog = 5i32,
        PunctualLit = 1i32,
        PunctualSimpleLit = 2i32,
        SSAOOnly = 6i32,
        StencilVolume = 0i32,
    }
}
