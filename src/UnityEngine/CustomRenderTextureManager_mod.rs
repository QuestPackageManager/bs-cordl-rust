use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CustomRenderTextureManager")]
cordl_type! {
    #[il2cpp("UnityEngine", "CustomRenderTextureManager", feature = "UnityEngine+CustomRenderTextureManager")]
    class CustomRenderTextureManager: __il::Il2CppObject {
        methods {
            static fn InvokeOnTextureLoaded_Internal(source: __il::Gc<crate::UnityEngine::CustomRenderTexture>);
            static fn InvokeOnTextureUnloaded_Internal(source: __il::Gc<crate::UnityEngine::CustomRenderTexture>);
        }
    }
}
