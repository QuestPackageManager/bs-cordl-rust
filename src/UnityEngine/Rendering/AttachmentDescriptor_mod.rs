use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+AttachmentDescriptor")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "AttachmentDescriptor", feature = "UnityEngine+Rendering+AttachmentDescriptor")]
    struct AttachmentDescriptor {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::AttachmentDescriptor>,
        }
        fields {
            pub m_LoadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction,
            pub m_StoreAction: crate::UnityEngine::Rendering::RenderBufferStoreAction,
            pub m_Format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
            pub m_LoadStoreTarget: crate::UnityEngine::Rendering::RenderTargetIdentifier,
            pub m_ResolveTarget: crate::UnityEngine::Rendering::RenderTargetIdentifier,
            pub m_ClearColor: crate::UnityEngine::Color,
            pub m_ClearDepth: f32,
            pub m_ClearStencil: u32,
        }
        methods {
            inst fn ConfigureClear(clearColor: crate::UnityEngine::Color, clearDepth: f32, clearStencil: u32);
            inst fn ConfigureResolveTarget(target: crate::UnityEngine::Rendering::RenderTargetIdentifier);
            inst fn ConfigureTarget(target: crate::UnityEngine::Rendering::RenderTargetIdentifier, loadExistingContents: bool, storeResults: bool);
            inst fn Equals_AttachmentDescriptor0(other: crate::UnityEngine::Rendering::AttachmentDescriptor) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) = ".ctor";
            inst fn get_graphicsFormat() -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            inst fn get_loadStoreTarget() -> crate::UnityEngine::Rendering::RenderTargetIdentifier;
            static fn op_Inequality(left: crate::UnityEngine::Rendering::AttachmentDescriptor, right: crate::UnityEngine::Rendering::AttachmentDescriptor) -> bool;
            inst fn set_clearColor(value: crate::UnityEngine::Color);
            inst fn set_clearDepth(value: f32);
            inst fn set_clearStencil(value: u32);
            inst fn set_loadAction(value: crate::UnityEngine::Rendering::RenderBufferLoadAction);
            inst fn set_loadStoreTarget(value: crate::UnityEngine::Rendering::RenderTargetIdentifier);
            inst fn set_resolveTarget(value: crate::UnityEngine::Rendering::RenderTargetIdentifier);
            inst fn set_storeAction(value: crate::UnityEngine::Rendering::RenderBufferStoreAction);
        }
    }
}
