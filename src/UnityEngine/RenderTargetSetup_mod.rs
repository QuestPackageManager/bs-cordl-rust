use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RenderTargetSetup")]
cordl_type! {
    #[il2cpp("UnityEngine", "RenderTargetSetup", feature = "UnityEngine+RenderTargetSetup")]
    struct RenderTargetSetup {
        fields {
            pub color: __il::Gc<__il::Il2CppArray<crate::UnityEngine::RenderBuffer>>,
            pub depth: crate::UnityEngine::RenderBuffer,
            pub mipLevel: i32,
            pub cubemapFace: crate::UnityEngine::CubemapFace,
            pub depthSlice: i32,
            pub colorLoad: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderBufferLoadAction>>,
            pub colorStore: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderBufferStoreAction>>,
            pub depthLoad: crate::UnityEngine::Rendering::RenderBufferLoadAction,
            pub depthStore: crate::UnityEngine::Rendering::RenderBufferStoreAction,
        }
    }
}
