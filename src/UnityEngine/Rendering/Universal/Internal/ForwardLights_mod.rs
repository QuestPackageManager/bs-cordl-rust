use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+ForwardLights")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "ForwardLights", feature = "UnityEngine+Rendering+Universal+Internal+ForwardLights")]
    class ForwardLights: __il::Il2CppObject {
        fields {
            pub m_AdditionalLightsBufferId: i32,
            pub m_AdditionalLightsIndicesId: i32,
            pub m_MixedLightingSetup: crate::UnityEngine::Rendering::Universal::MixedLightingSetup,
            pub m_AdditionalLightPositions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_AdditionalLightColors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_AdditionalLightAttenuations: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_AdditionalLightSpotDirections: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_AdditionalLightOcclusionProbeChannels: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_AdditionalLightsLayerMasks: __il::Gc<__il::Il2CppArray<f32>>,
            pub m_UseStructuredBuffer: bool,
            pub m_UseForwardPlus: bool,
            pub m_DirectionalLightCount: i32,
            pub m_ActualTileWidth: i32,
            pub m_TileResolution: crate::Unity::Mathematics::int2,
            pub m_CullingHandle: crate::Unity::Jobs::JobHandle,
            pub m_ZBins: crate::Unity::Collections::NativeArray_1<u32>,
            pub m_ZBinsBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_TileMasks: crate::Unity::Collections::NativeArray_1<u32>,
            pub m_TileMasksBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_LightCookieManager: __il::Gc<crate::UnityEngine::Rendering::Universal::LightCookieManager>,
            pub m_ReflectionProbeManager: crate::UnityEngine::Rendering::Universal::ReflectionProbeManager,
            pub m_WordsPerTile: i32,
            pub m_ZBinScale: f32,
            pub m_ZBinOffset: f32,
            pub m_LightCount: i32,
            pub m_BinCount: i32,
        }
        consts {
            k_SetupLightConstants: &'static str = "Setup Light Constants";
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+ForwardLights+InitParams")]
            pub InitParams = crate::UnityEngine::Rendering::Universal::Internal::ForwardLights_InitParams;
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+ForwardLights+LightConstantBuffer")]
            pub LightConstantBuffer = crate::UnityEngine::Rendering::Universal::Internal::ForwardLights_LightConstantBuffer;
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+ForwardLights+SetupLightPassData")]
            pub SetupLightPassData = crate::UnityEngine::Rendering::Universal::Internal::ForwardLights_SetupLightPassData;
        }
        methods {
            static fn AlignByteCount(count: i32, align: i32) -> i32;
            inst fn Cleanup();
            inst fn CreateForwardPlusBuffers();
            static fn GetViewParams(isOrthographic: bool, viewToClip: crate::Unity::Mathematics::float4x4, viewPlaneBot: __il::ByRefMut<f32>, viewPlaneTop: __il::ByRefMut<f32>, viewToViewportScaleBias: __il::ByRefMut<crate::Unity::Mathematics::float4>);
            inst fn InitializeLightConstants(lights: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::VisibleLight>, lightIndex: i32, supportsLightLayers: bool, lightPos: __il::ByRefMut<crate::UnityEngine::Vector4>, lightColor: __il::ByRefMut<crate::UnityEngine::Vector4>, lightAttenuation: __il::ByRefMut<crate::UnityEngine::Vector4>, lightSpotDir: __il::ByRefMut<crate::UnityEngine::Vector4>, lightOcclusionProbeChannel: __il::ByRefMut<crate::UnityEngine::Vector4>, lightLayerMask: __il::ByRefMut<u32>, isSubtractive: __il::ByRefMut<bool>);
            ctor fn New_0();
            ctor fn New_ForwardLights_InitParams1(initParams: crate::UnityEngine::Rendering::Universal::Internal::ForwardLights_InitParams);
            inst fn PreSetup(renderingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>);
            static fn ScheduleClusteringJobs(hasMainLight: bool, supportsAdditionalLights: bool, lights: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::VisibleLight>, probes: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::VisibleReflectionProbe>, zBins: crate::Unity::Collections::NativeArray_1<u32>, tileMasks: crate::Unity::Collections::NativeArray_1<u32>, worldToViews: crate::UnityEngine::Rendering::Universal::Fixed2_1<crate::Unity::Mathematics::float4x4>, viewToClips: crate::UnityEngine::Rendering::Universal::Fixed2_1<crate::Unity::Mathematics::float4x4>, viewCount: i32, screenResolution: crate::Unity::Mathematics::int2, nearClipPlane: f32, farClipPlane: f32, isOrthographic: bool, localLightCount: __il::ByRefMut<i32>, directionalLightCount: __il::ByRefMut<i32>, binCount: __il::ByRefMut<i32>, zBinScale: __il::ByRefMut<f32>, zBinOffset: __il::ByRefMut<f32>, tileResolution: __il::ByRefMut<crate::Unity::Mathematics::int2>, actualTileWidth: __il::ByRefMut<i32>, wordsPerTile: __il::ByRefMut<i32>) -> crate::Unity::Jobs::JobHandle;
            inst fn Setup(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            inst fn SetupAdditionalLightConstants(cmd: __il::Gc<crate::UnityEngine::Rendering::UnsafeCommandBuffer>, cullResults: __il::ByRefMut<crate::UnityEngine::Rendering::CullingResults>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>);
            inst fn SetupLights(cmd: __il::Gc<crate::UnityEngine::Rendering::UnsafeCommandBuffer>, renderingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>);
            inst fn SetupMainLightConstants(cmd: __il::Gc<crate::UnityEngine::Rendering::UnsafeCommandBuffer>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>);
            inst fn SetupPerObjectLightIndices(cullResults: crate::UnityEngine::Rendering::CullingResults, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>) -> i32;
            inst fn SetupRenderGraphLights(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, renderingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>);
            inst fn SetupShaderLightConstants(cmd: __il::Gc<crate::UnityEngine::Rendering::UnsafeCommandBuffer>, cullResults: __il::ByRefMut<crate::UnityEngine::Rendering::CullingResults>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>);
            static fn _ScheduleClusteringJobs_g__IsProbeGreater_41_0(probe: crate::UnityEngine::Rendering::VisibleReflectionProbe, otherProbe: crate::UnityEngine::Rendering::VisibleReflectionProbe) -> bool = "<ScheduleClusteringJobs>g__IsProbeGreater|41_0";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ForwardLights_InitParams1(initParams: crate::UnityEngine::Rendering::Universal::Internal::ForwardLights_InitParams) = ".ctor";
            inst fn get_reflectionProbeManager() -> crate::UnityEngine::Rendering::Universal::ReflectionProbeManager;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+ForwardLights+InitParams")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "ForwardLights/InitParams", feature = "UnityEngine+Rendering+Universal+Internal+ForwardLights+InitParams")]
    struct ForwardLights_InitParams {
        fields {
            pub lightCookieManager: __il::Gc<crate::UnityEngine::Rendering::Universal::LightCookieManager>,
            pub forwardPlus: bool,
        }
        methods {
            static fn Create() -> crate::UnityEngine::Rendering::Universal::Internal::ForwardLights_InitParams;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+ForwardLights+LightConstantBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "ForwardLights/LightConstantBuffer", feature = "UnityEngine+Rendering+Universal+Internal+ForwardLights+LightConstantBuffer")]
    class ForwardLights_LightConstantBuffer: __il::Il2CppObject {}
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+ForwardLights+SetupLightPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "ForwardLights/SetupLightPassData", feature = "UnityEngine+Rendering+Universal+Internal+ForwardLights+SetupLightPassData")]
    class ForwardLights_SetupLightPassData: __il::Il2CppObject {
        fields {
            pub renderingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>,
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
            pub lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>,
            pub forwardLights: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::ForwardLights>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
