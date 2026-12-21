use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ZenjectSceneLoader")]
cordl_type! {
    #[il2cpp("Zenject", "ZenjectSceneLoader", feature = "Zenject+ZenjectSceneLoader")]
    class ZenjectSceneLoader: __il::Il2CppObject {
        fields {
            pub _projectKernel: __il::Gc<crate::Zenject::ProjectKernel>,
            pub _sceneContainer: __il::Gc<crate::Zenject::DiContainer>,
        }
        methods {
            inst fn LoadSceneAsync_Il2CppString0(sceneName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::AsyncOperation> = "LoadSceneAsync";
            inst fn LoadSceneAsync_Il2CppString_LoadSceneMode1(sceneName: __il::Gc<__il::Il2CppString>, loadMode: crate::UnityEngine::SceneManagement::LoadSceneMode) -> __il::Gc<crate::UnityEngine::AsyncOperation> = "LoadSceneAsync";
            inst fn LoadSceneAsync_Il2CppString_LoadSceneMode_Action_1_2(sceneName: __il::Gc<__il::Il2CppString>, loadMode: crate::UnityEngine::SceneManagement::LoadSceneMode, extraBindings: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>) -> __il::Gc<crate::UnityEngine::AsyncOperation> = "LoadSceneAsync";
            inst fn LoadSceneAsync_Il2CppString_LoadSceneMode_Action_1_Action_1_LoadSceneRelationship_Action_1_4(sceneName: __il::Gc<__il::Il2CppString>, loadMode: crate::UnityEngine::SceneManagement::LoadSceneMode, extraBindingsEarly: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>, extraBindings: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>, containerMode: crate::Zenject::LoadSceneRelationship, extraBindingsLate: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>) -> __il::Gc<crate::UnityEngine::AsyncOperation> = "LoadSceneAsync";
            inst fn LoadSceneAsync_Il2CppString_LoadSceneMode_Action_1_LoadSceneRelationship3(sceneName: __il::Gc<__il::Il2CppString>, loadMode: crate::UnityEngine::SceneManagement::LoadSceneMode, extraBindings: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>, containerMode: crate::Zenject::LoadSceneRelationship) -> __il::Gc<crate::UnityEngine::AsyncOperation> = "LoadSceneAsync";
            inst fn LoadSceneAsync_i32_5(sceneIndex: i32) -> __il::Gc<crate::UnityEngine::AsyncOperation> = "LoadSceneAsync";
            inst fn LoadSceneAsync_i32_LoadSceneMode6(sceneIndex: i32, loadMode: crate::UnityEngine::SceneManagement::LoadSceneMode) -> __il::Gc<crate::UnityEngine::AsyncOperation> = "LoadSceneAsync";
            inst fn LoadSceneAsync_i32_LoadSceneMode_Action_1_7(sceneIndex: i32, loadMode: crate::UnityEngine::SceneManagement::LoadSceneMode, extraBindings: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>) -> __il::Gc<crate::UnityEngine::AsyncOperation> = "LoadSceneAsync";
            inst fn LoadSceneAsync_i32_LoadSceneMode_Action_1_LoadSceneRelationship8(sceneIndex: i32, loadMode: crate::UnityEngine::SceneManagement::LoadSceneMode, extraBindings: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>, containerMode: crate::Zenject::LoadSceneRelationship) -> __il::Gc<crate::UnityEngine::AsyncOperation> = "LoadSceneAsync";
            inst fn LoadSceneAsync_i32_LoadSceneMode_Action_1_LoadSceneRelationship_Action_1_9(sceneIndex: i32, loadMode: crate::UnityEngine::SceneManagement::LoadSceneMode, extraBindings: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>, containerMode: crate::Zenject::LoadSceneRelationship, extraBindingsLate: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>) -> __il::Gc<crate::UnityEngine::AsyncOperation> = "LoadSceneAsync";
            inst fn LoadSceneFromAddressablesAsync(sceneName: __il::Gc<__il::Il2CppString>, loadMode: crate::UnityEngine::SceneManagement::LoadSceneMode, activateOnLoad: bool, priority: i32, extraBindingsEarly: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>, extraBindings: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>, containerMode: crate::Zenject::LoadSceneRelationship, extraBindingsLate: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>;
            inst fn LoadScene_Il2CppString0(sceneName: __il::Gc<__il::Il2CppString>) = "LoadScene";
            inst fn LoadScene_Il2CppString_LoadSceneMode1(sceneName: __il::Gc<__il::Il2CppString>, loadMode: crate::UnityEngine::SceneManagement::LoadSceneMode) = "LoadScene";
            inst fn LoadScene_Il2CppString_LoadSceneMode_Action_1_2(sceneName: __il::Gc<__il::Il2CppString>, loadMode: crate::UnityEngine::SceneManagement::LoadSceneMode, extraBindings: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>) = "LoadScene";
            inst fn LoadScene_Il2CppString_LoadSceneMode_Action_1_LoadSceneRelationship3(sceneName: __il::Gc<__il::Il2CppString>, loadMode: crate::UnityEngine::SceneManagement::LoadSceneMode, extraBindings: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>, containerMode: crate::Zenject::LoadSceneRelationship) = "LoadScene";
            inst fn LoadScene_Il2CppString_LoadSceneMode_Action_1_LoadSceneRelationship_Action_1_4(sceneName: __il::Gc<__il::Il2CppString>, loadMode: crate::UnityEngine::SceneManagement::LoadSceneMode, extraBindings: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>, containerMode: crate::Zenject::LoadSceneRelationship, extraBindingsLate: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>) = "LoadScene";
            inst fn LoadScene_i32_5(sceneIndex: i32) = "LoadScene";
            inst fn LoadScene_i32_LoadSceneMode6(sceneIndex: i32, loadMode: crate::UnityEngine::SceneManagement::LoadSceneMode) = "LoadScene";
            inst fn LoadScene_i32_LoadSceneMode_Action_1_7(sceneIndex: i32, loadMode: crate::UnityEngine::SceneManagement::LoadSceneMode, extraBindings: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>) = "LoadScene";
            inst fn LoadScene_i32_LoadSceneMode_Action_1_LoadSceneRelationship8(sceneIndex: i32, loadMode: crate::UnityEngine::SceneManagement::LoadSceneMode, extraBindings: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>, containerMode: crate::Zenject::LoadSceneRelationship) = "LoadScene";
            inst fn LoadScene_i32_LoadSceneMode_Action_1_LoadSceneRelationship_Action_1_9(sceneIndex: i32, loadMode: crate::UnityEngine::SceneManagement::LoadSceneMode, extraBindings: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>, containerMode: crate::Zenject::LoadSceneRelationship, extraBindingsLate: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>) = "LoadScene";
            ctor fn New(sceneRoot: __il::Gc<crate::Zenject::SceneContext>, projectKernel: __il::Gc<crate::Zenject::ProjectKernel>);
            inst fn PrepareBindingForLoadedScene(extraBindingsCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>);
            inst fn PrepareForLoadScene(loadMode: crate::UnityEngine::SceneManagement::LoadSceneMode, extraBindingsEarly: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>, extraBindings: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>, extraBindingsLate: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>, containerMode: crate::Zenject::LoadSceneRelationship);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(sceneRoot: __il::Gc<crate::Zenject::SceneContext>, projectKernel: __il::Gc<crate::Zenject::ProjectKernel>) = ".ctor";
        }
    }
}
