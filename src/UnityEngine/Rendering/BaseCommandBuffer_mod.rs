use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BaseCommandBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BaseCommandBuffer", feature = "UnityEngine+Rendering+BaseCommandBuffer")]
    class BaseCommandBuffer: __il::Il2CppObject {
        fields {
            pub m_WrappedCommandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
            pub m_ExecutingPass: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>,
        }
        methods {
            ctor fn New(wrapped: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, executingPass: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>, isAsync: bool);
            inst fn ThrowIfGlobalStateNotAllowed();
            inst fn ThrowIfRasterNotAllowed();
            inst fn ValidateTextureHandle(h: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn ValidateTextureHandleRead(h: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn ValidateTextureHandleWrite(h: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn _ctor(wrapped: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, executingPass: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>, isAsync: bool) = ".ctor";
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_sizeInBytes() -> i32;
        }
    }
}
