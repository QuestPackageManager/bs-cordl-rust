use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SceneManagement+SceneManagerAPI")]
cordl_type! {
    #[il2cpp("UnityEngine.SceneManagement", "SceneManagerAPI", feature = "UnityEngine+SceneManagement+SceneManagerAPI")]
    class SceneManagerAPI: __il::Il2CppObject {
        methods {
            virtual(4) fn GetNumScenesInBuildSettings() -> i32;
            virtual(6) fn LoadFirstScene(mustLoadAsync: bool) -> __il::Gc<crate::UnityEngine::AsyncOperation>;
            virtual(5) fn LoadSceneAsyncByNameOrIndex(sceneName: __il::Gc<__il::Il2CppString>, sceneBuildIndex: i32, parameters: crate::UnityEngine::SceneManagement::LoadSceneParameters, mustCompleteNextFrame: bool) -> __il::Gc<crate::UnityEngine::AsyncOperation>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_ActiveAPI() -> __il::Gc<crate::UnityEngine::SceneManagement::SceneManagerAPI>;
            static fn get_overrideAPI() -> __il::Gc<crate::UnityEngine::SceneManagement::SceneManagerAPI>;
        }
    }
}
