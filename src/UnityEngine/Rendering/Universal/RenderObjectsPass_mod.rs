use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+RenderObjectsPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "RenderObjectsPass", feature = "UnityEngine+Rendering+Universal+RenderObjectsPass")]
    class RenderObjectsPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass, fields_at = 0x5c {
        fields {
            pub renderQueueType: crate::UnityEngine::Rendering::Universal::RenderQueueType,
            pub m_FilteringSettings: crate::UnityEngine::Rendering::FilteringSettings,
            pub m_CameraSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::RenderObjects_CustomCameraSettings>,
            pub _overrideMaterial_k__BackingField: __il::Gc<crate::UnityEngine::Material>,
            pub _overrideMaterialPassIndex_k__BackingField: i32,
            pub _overrideShader_k__BackingField: __il::Gc<crate::UnityEngine::Shader>,
            pub _overrideShaderPassIndex_k__BackingField: i32,
            pub m_ShaderTagIdList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ShaderTagId>>,
            pub m_PassData: __il::Gc<crate::UnityEngine::Rendering::Universal::RenderObjectsPass_PassData>,
            pub m_RenderStateBlock: crate::UnityEngine::Rendering::RenderStateBlock,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+RenderObjectsPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::RenderObjectsPass_PassData;
        }
        methods {
            virtual(9) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            static fn ExecutePass(passData: __il::Gc<crate::UnityEngine::Rendering::Universal::RenderObjectsPass_PassData>, cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, rendererList: crate::UnityEngine::Rendering::RendererList, isYFlipped: bool);
            inst fn Init(renderPassEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent, shaderTags: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, renderQueueType: crate::UnityEngine::Rendering::Universal::RenderQueueType, layerMask: i32, cameraSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::RenderObjects_CustomCameraSettings>);
            inst fn InitPassData(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, passData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::RenderObjectsPass_PassData>>);
            inst fn InitRendererLists(renderingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, passData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::RenderObjectsPass_PassData>>, context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, useRenderGraph: bool);
            ctor fn New_Il2CppString0(profilerTag: __il::Gc<__il::Il2CppString>, renderPassEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent, shaderTags: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, renderQueueType: crate::UnityEngine::Rendering::Universal::RenderQueueType, layerMask: i32, cameraSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::RenderObjects_CustomCameraSettings>);
            ctor fn New_URPProfileId1(profileId: crate::UnityEngine::Rendering::Universal::URPProfileId, renderPassEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent, shaderTags: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, renderQueueType: crate::UnityEngine::Rendering::Universal::RenderQueueType, layerMask: i32, cameraSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::RenderObjects_CustomCameraSettings>);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn SetDepthState(writeEnabled: bool, function: crate::UnityEngine::Rendering::CompareFunction);
            inst fn SetDetphState(writeEnabled: bool, function: crate::UnityEngine::Rendering::CompareFunction);
            inst fn SetStencilState(reference: i32, compareFunction: crate::UnityEngine::Rendering::CompareFunction, passOp: crate::UnityEngine::Rendering::StencilOp, failOp: crate::UnityEngine::Rendering::StencilOp, zFailOp: crate::UnityEngine::Rendering::StencilOp);
            inst fn _ctor_Il2CppString0(profilerTag: __il::Gc<__il::Il2CppString>, renderPassEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent, shaderTags: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, renderQueueType: crate::UnityEngine::Rendering::Universal::RenderQueueType, layerMask: i32, cameraSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::RenderObjects_CustomCameraSettings>) = ".ctor";
            inst fn _ctor_URPProfileId1(profileId: crate::UnityEngine::Rendering::Universal::URPProfileId, renderPassEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent, shaderTags: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, renderQueueType: crate::UnityEngine::Rendering::Universal::RenderQueueType, layerMask: i32, cameraSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::RenderObjects_CustomCameraSettings>) = ".ctor";
            inst fn get_overrideMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_overrideMaterialPassIndex() -> i32;
            inst fn get_overrideShader() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_overrideShaderPassIndex() -> i32;
            inst fn set_overrideMaterial(value: __il::Gc<crate::UnityEngine::Material>);
            inst fn set_overrideMaterialPassIndex(value: i32);
            inst fn set_overrideShader(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_overrideShaderPassIndex(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+RenderObjectsPass+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "RenderObjectsPass/PassData", feature = "UnityEngine+Rendering+Universal+RenderObjectsPass+PassData")]
    class RenderObjectsPass_PassData: __il::Il2CppObject {
        fields {
            pub cameraSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::RenderObjects_CustomCameraSettings>,
            pub renderPassEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent,
            pub color: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub rendererListHdl: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
            pub debugRendererLists: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugRendererLists>,
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
            pub rendererList: crate::UnityEngine::Rendering::RendererList,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
