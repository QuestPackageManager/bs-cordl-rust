use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+TextureAccess")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "TextureAccess", feature = "UnityEngine+Rendering+RenderGraphModule+TextureAccess")]
    struct TextureAccess {
        fields {
            pub textureHandle: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub mipLevel: i32,
            pub depthSlice: i32,
            pub flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags,
        }
        methods {
            inst fn _ctor_AccessFlags_i32_i32_0(handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags, mipLevel: i32, depthSlice: i32) = ".ctor";
            inst fn _ctor_ByRef1(access: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureAccess>, handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>) = ".ctor";
        }
    }
}
