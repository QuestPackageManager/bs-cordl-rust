use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SceneManagement+SceneManagerAPIInternal")]
cordl_type! {
    #[il2cpp("UnityEngine.SceneManagement", "SceneManagerAPIInternal", feature = "UnityEngine+SceneManagement+SceneManagerAPIInternal")]
    class SceneManagerAPIInternal: __il::Il2CppObject {
        methods {
            static fn GetNumScenesInBuildSettings() -> i32;
            static fn LoadSceneAsyncNameIndexInternal(sceneName: __il::Gc<__il::Il2CppString>, sceneBuildIndex: i32, parameters: crate::UnityEngine::SceneManagement::LoadSceneParameters, mustCompleteNextFrame: bool) -> __il::Gc<crate::UnityEngine::AsyncOperation>;
            static fn LoadSceneAsyncNameIndexInternal_Injected(sceneName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, sceneBuildIndex: i32, parameters: __il::ByRef<crate::UnityEngine::SceneManagement::LoadSceneParameters>, mustCompleteNextFrame: bool) -> crate::System::IntPtr;
        }
    }
}
