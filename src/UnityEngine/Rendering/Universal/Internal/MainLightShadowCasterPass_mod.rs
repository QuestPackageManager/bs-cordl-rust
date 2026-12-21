use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+MainLightShadowCasterPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "MainLightShadowCasterPass", feature = "UnityEngine+Rendering+Universal+Internal+MainLightShadowCasterPass")]
    class MainLightShadowCasterPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub m_MainLightShadowmapTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub renderTargetWidth: i32,
            pub renderTargetHeight: i32,
            pub m_ShadowCasterCascadesCount: i32,
            pub m_CreateEmptyShadowmap: bool,
            pub m_EmptyShadowmapNeedsClear: bool,
            pub m_CascadeBorder: f32,
            pub m_MaxShadowDistanceSq: f32,
            pub m_PassData: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::MainLightShadowCasterPass_PassData>,
            pub m_EmptyMainLightShadowmapTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_MainLightShadowDescriptor: crate::UnityEngine::RenderTextureDescriptor,
            pub m_CascadeSplitDistances: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_MainLightShadowMatrices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_ProfilingSetupSampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
            pub m_CascadeSlices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::Universal::ShadowSliceData>>,
        }
        consts {
            k_EmptyMainLightShadowMapTextureName: &'static str = "_EmptyMainLightShadowmapTexture";
            k_EmptyShadowMapDimensions: i32 = 1i32;
            k_MainLightShadowMapTextureName: &'static str = "_MainLightShadowmapTexture";
            k_MaxCascades: i32 = 4i32;
            k_ShadowmapBufferBits: i32 = 16i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+MainLightShadowCasterPass+MainLightShadowConstantBuffer")]
            pub MainLightShadowConstantBuffer = crate::UnityEngine::Rendering::Universal::Internal::MainLightShadowCasterPass_MainLightShadowConstantBuffer;
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+MainLightShadowCasterPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::Internal::MainLightShadowCasterPass_PassData;
        }
        methods {
            inst fn Clear();
            virtual(7) fn Configure(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cameraTextureDescriptor: crate::UnityEngine::RenderTextureDescriptor);
            inst fn Dispose();
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            inst fn InitPassData(passData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::Internal::MainLightShadowCasterPass_PassData>>, renderingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>);
            inst fn InitRendererLists(passData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::Internal::MainLightShadowCasterPass_PassData>>, context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, useRenderGraph: bool);
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent);
            inst fn Render(graph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn RenderMainLightCascadeShadowmap(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, data: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::Internal::MainLightShadowCasterPass_PassData>>, isRenderGraph: bool);
            static fn SetShadowParamsForEmptyShadowmap(rasterCommandBuffer: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>);
            inst fn SetupForEmptyRendering(stripShadowsOffVariants: bool, light: __il::Gc<crate::UnityEngine::Light>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>) -> bool;
            inst fn SetupMainLightShadowReceiverConstants(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, shadowLight: __il::ByRefMut<crate::UnityEngine::Rendering::VisibleLight>, shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>);
            inst fn Setup_ByRefMut0(renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>) -> bool = "Setup";
            inst fn Setup_UniversalRenderingData_UniversalCameraData_UniversalLightData_UniversalShadowData1(renderingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>) -> bool = "Setup";
            inst fn UpdateTextureDescriptorIfNeeded();
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+MainLightShadowCasterPass+MainLightShadowConstantBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "MainLightShadowCasterPass/MainLightShadowConstantBuffer", feature = "UnityEngine+Rendering+Universal+Internal+MainLightShadowCasterPass+MainLightShadowConstantBuffer")]
    class MainLightShadowCasterPass_MainLightShadowConstantBuffer: __il::Il2CppObject {}
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+MainLightShadowCasterPass+PassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "MainLightShadowCasterPass/PassData", feature = "UnityEngine+Rendering+Universal+Internal+MainLightShadowCasterPass+PassData")]
    class MainLightShadowCasterPass_PassData: __il::Il2CppObject {
        fields {
            pub emptyShadowmap: bool,
            pub renderingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>,
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
            pub lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>,
            pub shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>,
            pub pass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::MainLightShadowCasterPass>,
            pub shadowmapTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub shadowRendererLists: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RendererList>>,
            pub shadowRendererListsHandle: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
