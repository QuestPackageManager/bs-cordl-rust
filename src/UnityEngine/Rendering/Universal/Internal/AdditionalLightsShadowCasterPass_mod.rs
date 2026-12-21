use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+AdditionalLightsShadowCasterPass"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "AdditionalLightsShadowCasterPass", feature = "UnityEngine+Rendering+Universal+Internal+AdditionalLightsShadowCasterPass")]
    class AdditionalLightsShadowCasterPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub m_AdditionalLightsShadowmapHandle: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub renderTargetWidth: i32,
            pub renderTargetHeight: i32,
            pub m_CreateEmptyShadowmap: bool,
            pub m_EmptyShadowmapNeedsClear: bool,
            pub m_IssuedMessageAboutShadowSlicesTooMany: bool,
            pub m_IssuedMessageAboutShadowMapsRescale: bool,
            pub m_IssuedMessageAboutShadowMapsTooBig: bool,
            pub m_IssuedMessageAboutRemovedShadowSlices: bool,
            pub m_UseStructuredBuffer: bool,
            pub m_MaxShadowDistanceSq: f32,
            pub m_CascadeBorder: f32,
            pub m_PassData: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::AdditionalLightsShadowCasterPass_PassData>,
            pub m_EmptyAdditionalLightShadowmapTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_VisibleLightIndexToIsCastingShadows: __il::Gc<__il::Il2CppArray<bool>>,
            pub m_VisibleLightIndexToAdditionalLightIndex: __il::Gc<__il::Il2CppArray<i16>>,
            pub m_AdditionalLightIndexToVisibleLightIndex: __il::Gc<__il::Il2CppArray<i16>>,
            pub m_AdditionalLightIndexToShadowParams: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_AdditionalLightShadowSliceIndexTo_WorldShadowMatrix: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_AdditionalLightsShadowSlices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::Universal::ShadowSliceData>>,
            pub m_GlobalShadowSliceIndexToPerLightShadowSliceIndex: __il::Gc<crate::System::Collections::Generic::List_1<u8>>,
            pub m_ShadowSliceToAdditionalLightIndex: __il::Gc<crate::System::Collections::Generic::List_1<i16>>,
            pub m_ShadowRequestsHashes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, u64>>,
            pub m_ProfilingSetupSampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
            pub m_AdditionalLightShadowDescriptor: crate::UnityEngine::RenderTextureDescriptor,
        }
        consts {
            k_AdditionalLightShadowMapTextureName: &'static str = "_AdditionalLightsShadowmapTexture";
            k_EmptyAdditionalLightShadowMapTextureName: &'static str = "_EmptyAdditionalLightShadowmapTexture";
            k_EmptyShadowMapDimensions: i32 = 1i32;
            k_LightTypeIdentifierInShadowParams_Point: f32 = 1f32;
            k_LightTypeIdentifierInShadowParams_Spot: f32 = 0f32;
            k_ShadowmapBufferBits: i32 = 16i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+AdditionalLightsShadowCasterPass+AdditionalShadowsConstantBuffer")]
            pub AdditionalShadowsConstantBuffer = crate::UnityEngine::Rendering::Universal::Internal::AdditionalLightsShadowCasterPass_AdditionalShadowsConstantBuffer;
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+AdditionalLightsShadowCasterPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::Internal::AdditionalLightsShadowCasterPass_PassData;
        }
        methods {
            static fn CalcGuardAngle(frustumAngleInDegrees: f32, guardBandSizeInTexels: f32, sliceResolutionInTexels: f32) -> f32;
            inst fn Clear();
            inst fn ComputeShadowRequestHash(lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>) -> u64;
            virtual(7) fn Configure(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cameraTextureDescriptor: crate::UnityEngine::RenderTextureDescriptor);
            inst fn Dispose();
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            inst fn GetLightTypeIdentifierForShadowParams(lightType: crate::UnityEngine::LightType) -> f32;
            static fn GetPointLightShadowFrustumFovBiasInDegrees(shadowSliceResolution: i32, shadowFiltering: bool) -> f32;
            inst fn GetShadowLightIndexFromLightIndex(visibleLightIndex: i32) -> i32;
            inst fn InitPassData(passData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::Internal::AdditionalLightsShadowCasterPass_PassData>>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>);
            inst fn InitRendererLists(cullResults: __il::ByRefMut<crate::UnityEngine::Rendering::CullingResults>, passData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::Internal::AdditionalLightsShadowCasterPass_PassData>>, context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, useRenderGraph: bool);
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent);
            inst fn Render(graph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn RenderAdditionalShadowmapAtlas(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, data: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::Internal::AdditionalLightsShadowCasterPass_PassData>>, useRenderGraph: bool);
            inst fn ResolutionLog2ForHash(resolution: i32) -> u64;
            static fn SetShadowParamsForEmptyShadowmap(rasterCommandBuffer: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>);
            inst fn SetupAdditionalLightsShadowReceiverConstants(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, allocatedShadowAtlasSize: crate::UnityEngine::Vector2Int, useStructuredBuffer: bool, softShadows: bool);
            inst fn SetupForEmptyRendering(stripShadowsOffVariants: bool, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>) -> bool;
            inst fn Setup_ByRefMut0(renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>) -> bool = "Setup";
            inst fn Setup_UniversalRenderingData_UniversalCameraData_UniversalLightData_UniversalShadowData1(renderingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>) -> bool = "Setup";
            inst fn UpdateTextureDescriptorIfNeeded();
            inst fn UsesBakedShadows(light: __il::Gc<crate::UnityEngine::Light>) -> bool;
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+AdditionalLightsShadowCasterPass+AdditionalShadowsConstantBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "AdditionalLightsShadowCasterPass/AdditionalShadowsConstantBuffer", feature = "UnityEngine+Rendering+Universal+Internal+AdditionalLightsShadowCasterPass+AdditionalShadowsConstantBuffer")]
    class AdditionalLightsShadowCasterPass_AdditionalShadowsConstantBuffer: __il::Il2CppObject {}
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+AdditionalLightsShadowCasterPass+PassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "AdditionalLightsShadowCasterPass/PassData", feature = "UnityEngine+Rendering+Universal+Internal+AdditionalLightsShadowCasterPass+PassData")]
    class AdditionalLightsShadowCasterPass_PassData: __il::Il2CppObject {
        fields {
            pub shadowmapID: i32,
            pub emptyShadowmap: bool,
            pub useStructuredBuffer: bool,
            pub stripShadowsOffVariants: bool,
            pub viewMatrix: crate::UnityEngine::Matrix4x4,
            pub allocatedShadowAtlasSize: crate::UnityEngine::Vector2Int,
            pub shadowmapTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>,
            pub shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>,
            pub pass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::AdditionalLightsShadowCasterPass>,
            pub shadowRendererLists: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RendererList>>,
            pub shadowRendererListsHdl: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
