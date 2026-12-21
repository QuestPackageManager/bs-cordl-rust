use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SceneManagement+SceneManager")]
cordl_type! {
    #[il2cpp("UnityEngine.SceneManagement", "SceneManager", feature = "UnityEngine+SceneManagement+SceneManager")]
    class SceneManager: __il::Il2CppObject {
        methods {
            static fn GetActiveScene() -> crate::UnityEngine::SceneManagement::Scene;
            static fn GetActiveScene_Injected(ret: __il::ByRefMut<crate::UnityEngine::SceneManagement::Scene>);
            static fn GetSceneAt(index: i32) -> crate::UnityEngine::SceneManagement::Scene;
            static fn GetSceneAt_Injected(index: i32, ret: __il::ByRefMut<crate::UnityEngine::SceneManagement::Scene>);
            static fn GetSceneByName(name: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::SceneManagement::Scene;
            static fn GetSceneByName_Injected(name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, ret: __il::ByRefMut<crate::UnityEngine::SceneManagement::Scene>);
            static fn Internal_ActiveSceneChanged(previousActiveScene: crate::UnityEngine::SceneManagement::Scene, newActiveScene: crate::UnityEngine::SceneManagement::Scene);
            static fn Internal_SceneLoaded(scene: crate::UnityEngine::SceneManagement::Scene, mode: crate::UnityEngine::SceneManagement::LoadSceneMode);
            static fn Internal_SceneUnloaded(scene: crate::UnityEngine::SceneManagement::Scene);
            static fn LoadFirstScene_Internal(_cordl_async: bool) -> __il::Gc<crate::UnityEngine::AsyncOperation>;
            static fn LoadSceneAsyncNameIndexInternal(sceneName: __il::Gc<__il::Il2CppString>, sceneBuildIndex: i32, parameters: crate::UnityEngine::SceneManagement::LoadSceneParameters, mustCompleteNextFrame: bool) -> __il::Gc<crate::UnityEngine::AsyncOperation>;
            static fn LoadSceneAsync_Il2CppString3(sceneName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::AsyncOperation> = "LoadSceneAsync";
            static fn LoadSceneAsync_Il2CppString_LoadSceneMode2(sceneName: __il::Gc<__il::Il2CppString>, mode: crate::UnityEngine::SceneManagement::LoadSceneMode) -> __il::Gc<crate::UnityEngine::AsyncOperation> = "LoadSceneAsync";
            static fn LoadSceneAsync_Il2CppString_LoadSceneParameters4(sceneName: __il::Gc<__il::Il2CppString>, parameters: crate::UnityEngine::SceneManagement::LoadSceneParameters) -> __il::Gc<crate::UnityEngine::AsyncOperation> = "LoadSceneAsync";
            static fn LoadSceneAsync_i32_LoadSceneMode0(sceneBuildIndex: i32, mode: crate::UnityEngine::SceneManagement::LoadSceneMode) -> __il::Gc<crate::UnityEngine::AsyncOperation> = "LoadSceneAsync";
            static fn LoadSceneAsync_i32_LoadSceneParameters1(sceneBuildIndex: i32, parameters: crate::UnityEngine::SceneManagement::LoadSceneParameters) -> __il::Gc<crate::UnityEngine::AsyncOperation> = "LoadSceneAsync";
            static fn LoadScene_Il2CppString1(sceneName: __il::Gc<__il::Il2CppString>) = "LoadScene";
            static fn LoadScene_Il2CppString_LoadSceneMode0(sceneName: __il::Gc<__il::Il2CppString>, mode: crate::UnityEngine::SceneManagement::LoadSceneMode) = "LoadScene";
            static fn LoadScene_Il2CppString_LoadSceneParameters2(sceneName: __il::Gc<__il::Il2CppString>, parameters: crate::UnityEngine::SceneManagement::LoadSceneParameters) -> crate::UnityEngine::SceneManagement::Scene = "LoadScene";
            static fn LoadScene_i32_LoadSceneMode3(sceneBuildIndex: i32, mode: crate::UnityEngine::SceneManagement::LoadSceneMode) = "LoadScene";
            static fn LoadScene_i32_LoadSceneParameters4(sceneBuildIndex: i32, parameters: crate::UnityEngine::SceneManagement::LoadSceneParameters) -> crate::UnityEngine::SceneManagement::Scene = "LoadScene";
            static fn MoveGameObjectToScene(go: __il::Gc<crate::UnityEngine::GameObject>, scene: crate::UnityEngine::SceneManagement::Scene);
            static fn MoveGameObjectToScene_Injected(go: crate::System::IntPtr, scene: __il::ByRef<crate::UnityEngine::SceneManagement::Scene>);
            static fn SetActiveScene(scene: crate::UnityEngine::SceneManagement::Scene) -> bool;
            static fn SetActiveScene_Injected(scene: __il::ByRef<crate::UnityEngine::SceneManagement::Scene>) -> bool;
            static fn UnloadSceneAsyncInternal(scene: crate::UnityEngine::SceneManagement::Scene, options: crate::UnityEngine::SceneManagement::UnloadSceneOptions) -> __il::Gc<crate::UnityEngine::AsyncOperation>;
            static fn UnloadSceneAsyncInternal_Injected(scene: __il::ByRef<crate::UnityEngine::SceneManagement::Scene>, options: crate::UnityEngine::SceneManagement::UnloadSceneOptions) -> crate::System::IntPtr;
            static fn UnloadSceneAsync_Scene0(scene: crate::UnityEngine::SceneManagement::Scene) -> __il::Gc<crate::UnityEngine::AsyncOperation> = "UnloadSceneAsync";
            static fn UnloadSceneAsync_UnloadSceneOptions1(scene: crate::UnityEngine::SceneManagement::Scene, options: crate::UnityEngine::SceneManagement::UnloadSceneOptions) -> __il::Gc<crate::UnityEngine::AsyncOperation> = "UnloadSceneAsync";
            static fn add_activeSceneChanged(value: __il::Gc<crate::UnityEngine::Events::UnityAction_2<crate::UnityEngine::SceneManagement::Scene, crate::UnityEngine::SceneManagement::Scene>>);
            static fn add_sceneLoaded(value: __il::Gc<crate::UnityEngine::Events::UnityAction_2<crate::UnityEngine::SceneManagement::Scene, crate::UnityEngine::SceneManagement::LoadSceneMode>>);
            static fn add_sceneUnloaded(value: __il::Gc<crate::UnityEngine::Events::UnityAction_1<crate::UnityEngine::SceneManagement::Scene>>);
            static fn get_sceneCount() -> i32;
            static fn get_sceneCountInBuildSettings() -> i32;
            static fn remove_activeSceneChanged(value: __il::Gc<crate::UnityEngine::Events::UnityAction_2<crate::UnityEngine::SceneManagement::Scene, crate::UnityEngine::SceneManagement::Scene>>);
            static fn remove_sceneLoaded(value: __il::Gc<crate::UnityEngine::Events::UnityAction_2<crate::UnityEngine::SceneManagement::Scene, crate::UnityEngine::SceneManagement::LoadSceneMode>>);
            static fn remove_sceneUnloaded(value: __il::Gc<crate::UnityEngine::Events::UnityAction_1<crate::UnityEngine::SceneManagement::Scene>>);
        }
    }
}
