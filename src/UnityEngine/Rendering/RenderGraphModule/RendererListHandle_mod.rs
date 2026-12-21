use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RendererListHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RendererListHandle", feature = "UnityEngine+Rendering+RenderGraphModule+RendererListHandle")]
    struct RendererListHandle {
        fields {
            pub _cordl_type: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandleType,
            pub m_IsValid: bool,
            pub _handle_k__BackingField: i32,
        }
        methods {
            inst fn IsValid() -> bool;
            inst fn _ctor(handle: i32, _cordl_type: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandleType) = ".ctor";
            inst fn get_handle() -> i32;
            static fn op_Implicit_RendererListHandle0(handle: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle) -> i32 = "op_Implicit";
            static fn op_Implicit_RendererListHandle1(rendererList: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle) -> crate::UnityEngine::Rendering::RendererList = "op_Implicit";
            inst fn set_handle(value: i32);
        }
    }
}
