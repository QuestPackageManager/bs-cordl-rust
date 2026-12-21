use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ScriptableRenderPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScriptableRenderPass", feature = "UnityEngine+Rendering+Universal+ScriptableRenderPass")]
    class ScriptableRenderPass: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::RenderGraphModule::IRenderGraphRecorder,
        }
        fields {
            pub _renderPassEvent_k__BackingField: crate::UnityEngine::Rendering::Universal::RenderPassEvent,
            pub m_ColorStoreActions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderBufferStoreAction>>,
            pub m_DepthStoreAction: crate::UnityEngine::Rendering::RenderBufferStoreAction,
            pub _requiresIntermediateTexture_k__BackingField: bool,
            pub m_OverriddenColorStoreActions: __il::Gc<__il::Il2CppArray<bool>>,
            pub m_OverriddenDepthStoreAction: bool,
            pub m_ProfingSampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
            pub m_PassName: __il::Gc<__il::Il2CppString>,
            pub m_RenderGraphSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::RenderGraphSettings>,
            pub _overrideCameraTarget_k__BackingField: bool,
            pub _isBlitRenderPass_k__BackingField: bool,
            pub _useNativeRenderPass_k__BackingField: bool,
            pub _breakGBufferAndDeferredRenderPass_k__BackingField: bool,
            pub _renderPassQueueIndex_k__BackingField: i32,
            pub m_ColorAttachmentIndices: crate::Unity::Collections::NativeArray_1<i32>,
            pub m_InputAttachmentIndices: crate::Unity::Collections::NativeArray_1<i32>,
            pub _renderTargetFormat_k__BackingField: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Experimental::Rendering::GraphicsFormat>>,
            pub m_ColorAttachments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>,
            pub m_InputAttachments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>,
            pub m_InputAttachmentIsTransient: __il::Gc<__il::Il2CppArray<bool>>,
            pub m_DepthAttachment: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_Input: crate::UnityEngine::Rendering::Universal::ScriptableRenderPassInput,
            pub m_ClearFlag: crate::UnityEngine::Rendering::ClearFlag,
            pub m_ClearColor: crate::UnityEngine::Color,
        }
        methods {
            inst fn Blit_ByRefMut_Material_i32_2(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, data: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>, material: __il::Gc<crate::UnityEngine::Material>, passIndex: i32) = "Blit";
            inst fn Blit_ByRefMut_RTHandle_Material_i32_3(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, data: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, material: __il::Gc<crate::UnityEngine::Material>, passIndex: i32) = "Blit";
            inst fn Blit_RTHandle_RTHandle_Material_i32_1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, destination: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, material: __il::Gc<crate::UnityEngine::Material>, passIndex: i32) = "Blit";
            inst fn Blit_RenderTargetIdentifier_RenderTargetIdentifier_Material_i32_0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: crate::UnityEngine::Rendering::RenderTargetIdentifier, destination: crate::UnityEngine::Rendering::RenderTargetIdentifier, material: __il::Gc<crate::UnityEngine::Material>, passIndex: i32) = "Blit";
            virtual(7) fn Configure(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cameraTextureDescriptor: crate::UnityEngine::RenderTextureDescriptor);
            inst fn ConfigureClear(clearFlag: crate::UnityEngine::Rendering::ClearFlag, clearColor: crate::UnityEngine::Color);
            inst fn ConfigureColorStoreAction(storeAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, attachmentIndex: u32);
            inst fn ConfigureColorStoreActions(storeActions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderBufferStoreAction>>);
            inst fn ConfigureDepthStoreAction(storeAction: crate::UnityEngine::Rendering::RenderBufferStoreAction);
            inst fn ConfigureInput(passInput: crate::UnityEngine::Rendering::Universal::ScriptableRenderPassInput);
            inst fn ConfigureInputAttachments_Il2CppArray1(inputs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>) = "ConfigureInputAttachments";
            inst fn ConfigureInputAttachments_Il2CppArray_Il2CppArray2(inputs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>, isTransient: __il::Gc<__il::Il2CppArray<bool>>) = "ConfigureInputAttachments";
            inst fn ConfigureInputAttachments_RTHandle__cordl_bool0(input: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, isTransient: bool) = "ConfigureInputAttachments";
            inst fn ConfigureTarget_Il2CppArray7(colorAttachments: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderTargetIdentifier>>) = "ConfigureTarget";
            inst fn ConfigureTarget_Il2CppArray8(colorAttachments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>) = "ConfigureTarget";
            inst fn ConfigureTarget_Il2CppArray_RTHandle3(colorAttachments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>, depthAttachment: __il::Gc<crate::UnityEngine::Rendering::RTHandle>) = "ConfigureTarget";
            inst fn ConfigureTarget_Il2CppArray_RTHandle_Il2CppArray4(colorAttachments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>, depthAttachment: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, formats: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Experimental::Rendering::GraphicsFormat>>) = "ConfigureTarget";
            inst fn ConfigureTarget_Il2CppArray_RenderTargetIdentifier2(colorAttachments: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderTargetIdentifier>>, depthAttachment: crate::UnityEngine::Rendering::RenderTargetIdentifier) = "ConfigureTarget";
            inst fn ConfigureTarget_RTHandle6(colorAttachment: __il::Gc<crate::UnityEngine::Rendering::RTHandle>) = "ConfigureTarget";
            inst fn ConfigureTarget_RTHandle_RTHandle1(colorAttachment: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, depthAttachment: __il::Gc<crate::UnityEngine::Rendering::RTHandle>) = "ConfigureTarget";
            inst fn ConfigureTarget_RenderTargetIdentifier5(colorAttachment: crate::UnityEngine::Rendering::RenderTargetIdentifier) = "ConfigureTarget";
            inst fn ConfigureTarget_RenderTargetIdentifier_RenderTargetIdentifier0(colorAttachment: crate::UnityEngine::Rendering::RenderTargetIdentifier, depthAttachment: crate::UnityEngine::Rendering::RenderTargetIdentifier) = "ConfigureTarget";
            inst fn CreateDrawingSettings_List_1_ByRefMut_SortingCriteria2(shaderTagIdList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ShaderTagId>>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>, sortingCriteria: crate::UnityEngine::Rendering::SortingCriteria) -> crate::UnityEngine::Rendering::DrawingSettings = "CreateDrawingSettings";
            inst fn CreateDrawingSettings_List_1_UniversalRenderingData_UniversalCameraData_UniversalLightData_SortingCriteria3(shaderTagIdList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ShaderTagId>>, renderingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, sortingCriteria: crate::UnityEngine::Rendering::SortingCriteria) -> crate::UnityEngine::Rendering::DrawingSettings = "CreateDrawingSettings";
            inst fn CreateDrawingSettings_ShaderTagId_ByRefMut_SortingCriteria0(shaderTagId: crate::UnityEngine::Rendering::ShaderTagId, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>, sortingCriteria: crate::UnityEngine::Rendering::SortingCriteria) -> crate::UnityEngine::Rendering::DrawingSettings = "CreateDrawingSettings";
            inst fn CreateDrawingSettings_ShaderTagId_UniversalRenderingData_UniversalCameraData_UniversalLightData_SortingCriteria1(shaderTagId: crate::UnityEngine::Rendering::ShaderTagId, renderingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, sortingCriteria: crate::UnityEngine::Rendering::SortingCriteria) -> crate::UnityEngine::Rendering::DrawingSettings = "CreateDrawingSettings";
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            virtual(5) fn FrameCleanup(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            static fn GetActiveDebugHandler(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>) -> __il::Gc<crate::UnityEngine::Rendering::Universal::DebugHandler>;
            static fn GetRenderPassEventRange(renderPassEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent) -> i32;
            inst fn IsInputAttachmentTransient(idx: i32) -> bool;
            ctor fn New();
            virtual(8) fn OnCameraCleanup(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            virtual(6) fn OnCameraSetup(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            virtual(9) fn OnFinishCameraStackRendering(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn ResetTarget();
            inst fn SetInputAttachmentTransient(idx: i32, isTransient: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_breakGBufferAndDeferredRenderPass() -> bool;
            inst fn get_clearColor() -> crate::UnityEngine::Color;
            inst fn get_clearFlag() -> crate::UnityEngine::Rendering::ClearFlag;
            inst fn get_colorAttachment() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderTargetIdentifier>>;
            inst fn get_colorAttachmentHandle() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn get_colorAttachmentHandles() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>;
            inst fn get_colorAttachments() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderTargetIdentifier>>;
            inst fn get_colorStoreActions() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderBufferStoreAction>>;
            inst fn get_depthAttachment() -> crate::UnityEngine::Rendering::RenderTargetIdentifier;
            inst fn get_depthAttachmentHandle() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn get_depthStoreAction() -> crate::UnityEngine::Rendering::RenderBufferStoreAction;
            inst fn get_input() -> crate::UnityEngine::Rendering::Universal::ScriptableRenderPassInput;
            inst fn get_isBlitRenderPass() -> bool;
            inst fn get_overriddenColorStoreActions() -> __il::Gc<__il::Il2CppArray<bool>>;
            inst fn get_overriddenDepthStoreAction() -> bool;
            inst fn get_overrideCameraTarget() -> bool;
            inst fn get_passName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_profilingSampler() -> __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>;
            inst fn get_renderPassEvent() -> crate::UnityEngine::Rendering::Universal::RenderPassEvent;
            inst fn get_renderPassQueueIndex() -> i32;
            inst fn get_renderTargetFormat() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Experimental::Rendering::GraphicsFormat>>;
            inst fn get_requiresIntermediateTexture() -> bool;
            inst fn get_useNativeRenderPass() -> bool;
            static fn op_GreaterThan(lhs: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderPass>, rhs: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderPass>) -> bool;
            static fn op_LessThan(lhs: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderPass>, rhs: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderPass>) -> bool;
            inst fn set_breakGBufferAndDeferredRenderPass(value: bool);
            inst fn set_isBlitRenderPass(value: bool);
            inst fn set_overrideCameraTarget(value: bool);
            inst fn set_profilingSampler(value: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>);
            inst fn set_renderPassEvent(value: crate::UnityEngine::Rendering::Universal::RenderPassEvent);
            inst fn set_renderPassQueueIndex(value: i32);
            inst fn set_renderTargetFormat(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Experimental::Rendering::GraphicsFormat>>);
            inst fn set_requiresIntermediateTexture(value: bool);
            inst fn set_useNativeRenderPass(value: bool);
        }
    }
}
