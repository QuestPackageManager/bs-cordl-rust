use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+CapturePass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "CapturePass", feature = "UnityEngine+Rendering+Universal+CapturePass")]
    class CapturePass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub m_CameraColorHandle: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+CapturePass+UnsafePassData")]
            pub UnsafePassData = crate::UnityEngine::Rendering::Universal::CapturePass_UnsafePassData;
        }
        methods {
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+CapturePass+UnsafePassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "CapturePass/UnsafePassData", feature = "UnityEngine+Rendering+Universal+CapturePass+UnsafePassData")]
    class CapturePass_UnsafePassData: __il::Il2CppObject {
        fields {
            pub source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub captureActions: __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::RenderTargetIdentifier, __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>>>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
