use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RenderTextureExtensions")]
cordl_type! {
    #[il2cpp("", "RenderTextureExtensions", feature = "RenderTextureExtensions")]
    class RenderTextureExtensions: __il::Il2CppObject {
        methods {
            static fn GetTexture2D(rt: __il::Gc<crate::UnityEngine::RenderTexture>) -> __il::Gc<crate::UnityEngine::Texture2D>;
        }
    }
}
