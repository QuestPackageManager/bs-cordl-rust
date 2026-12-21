use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+DrawObjectsPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "DrawObjectsPass", feature = "UnityEngine+Rendering+Universal+Internal+DrawObjectsPass")]
    class DrawObjectsPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass, fields_at = 0x5c {
        fields {
            pub m_IsActiveTargetBackBuffer: bool,
            pub m_FilteringSettings: crate::UnityEngine::Rendering::FilteringSettings,
            pub m_RenderStateBlock: crate::UnityEngine::Rendering::RenderStateBlock,
            pub m_ShaderTagIdList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ShaderTagId>>,
            pub m_IsOpaque: bool,
            pub m_ShouldTransparentsReceiveShadows: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+DrawObjectsPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::Internal::DrawObjectsPass_PassData;
        }
        methods {
            static fn CanDisableZWrite(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, isOpaque: bool) -> bool;
            virtual(7) fn Configure(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cameraTextureDescriptor: crate::UnityEngine::RenderTextureDescriptor);
            virtual(9) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            static fn ExecutePass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, data: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DrawObjectsPass_PassData>, rendererList: crate::UnityEngine::Rendering::RendererList, objectsWithErrorRendererList: crate::UnityEngine::Rendering::RendererList, yFlip: bool);
            inst fn Init(opaque: bool, evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, renderQueueRange: crate::UnityEngine::Rendering::RenderQueueRange, layerMask: crate::UnityEngine::LayerMask, stencilState: crate::UnityEngine::Rendering::StencilState, stencilReference: i32, shaderTagIds: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::ShaderTagId>>);
            inst fn InitPassData(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, passData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DrawObjectsPass_PassData>>, batchLayerMask: u32, isActiveTargetBackBuffer: bool);
            inst fn InitRendererLists(renderingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, passData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DrawObjectsPass_PassData>>, context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, useRenderGraph: bool, zWriteOff: bool);
            ctor fn New_Il2CppString_Il2CppArray__cordl_bool_RenderPassEvent_RenderQueueRange_LayerMask_StencilState_i32_0(profilerTag: __il::Gc<__il::Il2CppString>, shaderTagIds: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::ShaderTagId>>, opaque: bool, evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, renderQueueRange: crate::UnityEngine::Rendering::RenderQueueRange, layerMask: crate::UnityEngine::LayerMask, stencilState: crate::UnityEngine::Rendering::StencilState, stencilReference: i32);
            ctor fn New_Il2CppString__cordl_bool_RenderPassEvent_RenderQueueRange_LayerMask_StencilState_i32_1(profilerTag: __il::Gc<__il::Il2CppString>, opaque: bool, evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, renderQueueRange: crate::UnityEngine::Rendering::RenderQueueRange, layerMask: crate::UnityEngine::LayerMask, stencilState: crate::UnityEngine::Rendering::StencilState, stencilReference: i32);
            ctor fn New_URPProfileId__cordl_bool_RenderPassEvent_RenderQueueRange_LayerMask_StencilState_i32_2(profileId: crate::UnityEngine::Rendering::Universal::URPProfileId, opaque: bool, evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, renderQueueRange: crate::UnityEngine::Rendering::RenderQueueRange, layerMask: crate::UnityEngine::LayerMask, stencilState: crate::UnityEngine::Rendering::StencilState, stencilReference: i32);
            inst fn Render(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, colorTarget: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, depthTarget: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, mainShadowsTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, additionalShadowsTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, batchLayerMask: u32, isMainOpaquePass: bool);
            inst fn Setup(colorAttachment: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, renderingLayersTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, depthAttachment: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            inst fn _ctor_Il2CppString_Il2CppArray__cordl_bool_RenderPassEvent_RenderQueueRange_LayerMask_StencilState_i32_0(profilerTag: __il::Gc<__il::Il2CppString>, shaderTagIds: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::ShaderTagId>>, opaque: bool, evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, renderQueueRange: crate::UnityEngine::Rendering::RenderQueueRange, layerMask: crate::UnityEngine::LayerMask, stencilState: crate::UnityEngine::Rendering::StencilState, stencilReference: i32) = ".ctor";
            inst fn _ctor_Il2CppString__cordl_bool_RenderPassEvent_RenderQueueRange_LayerMask_StencilState_i32_1(profilerTag: __il::Gc<__il::Il2CppString>, opaque: bool, evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, renderQueueRange: crate::UnityEngine::Rendering::RenderQueueRange, layerMask: crate::UnityEngine::LayerMask, stencilState: crate::UnityEngine::Rendering::StencilState, stencilReference: i32) = ".ctor";
            inst fn _ctor_URPProfileId__cordl_bool_RenderPassEvent_RenderQueueRange_LayerMask_StencilState_i32_2(profileId: crate::UnityEngine::Rendering::Universal::URPProfileId, opaque: bool, evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, renderQueueRange: crate::UnityEngine::Rendering::RenderQueueRange, layerMask: crate::UnityEngine::LayerMask, stencilState: crate::UnityEngine::Rendering::StencilState, stencilReference: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+DrawObjectsPass+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "DrawObjectsPass/PassData", feature = "UnityEngine+Rendering+Universal+Internal+DrawObjectsPass+PassData")]
    class DrawObjectsPass_PassData: __il::Il2CppObject {
        fields {
            pub albedoHdl: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub depthHdl: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub screenSpaceIrradianceHdl: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
            pub isOpaque: bool,
            pub shouldTransparentsReceiveShadows: bool,
            pub batchLayerMask: u32,
            pub isActiveTargetBackBuffer: bool,
            pub rendererListHdl: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
            pub objectsWithErrorRendererListHdl: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
            pub debugRendererLists: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugRendererLists>,
            pub rendererList: crate::UnityEngine::Rendering::RendererList,
            pub objectsWithErrorRendererList: crate::UnityEngine::Rendering::RendererList,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
