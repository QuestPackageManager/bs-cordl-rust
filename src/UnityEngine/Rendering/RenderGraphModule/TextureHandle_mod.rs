use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+TextureHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "TextureHandle", feature = "UnityEngine+Rendering+RenderGraphModule+TextureHandle")]
    struct TextureHandle {
        fields {
            pub handle: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle,
            pub builtin: bool,
        }
        methods {
            inst fn GetDescriptor(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc;
            inst fn IsBuiltin() -> bool;
            inst fn IsValid() -> bool;
            inst fn _ctor_ByRef0(h: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) = ".ctor";
            inst fn _ctor_i32__cordl_bool__cordl_bool1(handle: i32, shared: bool, builtin: bool) = ".ctor";
            static fn get_nullHandle() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            static fn op_Implicit_TextureHandle0(texture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle) -> crate::UnityEngine::Rendering::RenderTargetIdentifier = "op_Implicit";
            static fn op_Implicit_TextureHandle1(texture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle) -> __il::Gc<crate::UnityEngine::Texture> = "op_Implicit";
            static fn op_Implicit_TextureHandle2(texture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle) -> __il::Gc<crate::UnityEngine::RenderTexture> = "op_Implicit";
            static fn op_Implicit_TextureHandle3(texture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle) -> __il::Gc<crate::UnityEngine::Rendering::RTHandle> = "op_Implicit";
        }
    }
}
