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
            inst fn _ctor(handle: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags, mipLevel: i32, depthSlice: i32) = ".ctor";
        }
    }
}
