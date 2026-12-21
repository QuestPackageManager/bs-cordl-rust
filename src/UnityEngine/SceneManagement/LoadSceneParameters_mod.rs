use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SceneManagement+LoadSceneParameters")]
cordl_type! {
    #[il2cpp("UnityEngine.SceneManagement", "LoadSceneParameters", feature = "UnityEngine+SceneManagement+LoadSceneParameters")]
    struct LoadSceneParameters {
        fields {
            pub m_LoadSceneMode: crate::UnityEngine::SceneManagement::LoadSceneMode,
            pub m_LocalPhysicsMode: crate::UnityEngine::SceneManagement::LocalPhysicsMode,
        }
        methods {
            inst fn _ctor(mode: crate::UnityEngine::SceneManagement::LoadSceneMode) = ".ctor";
        }
    }
}
