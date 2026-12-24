use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+ISceneProvider")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "ISceneProvider", feature = "UnityEngine+ResourceManagement+ResourceProviders+ISceneProvider")]
    interface ISceneProvider, contract = ISceneProvider_Methods {
        methods {
            virtual(0) fn ProvideScene_LoadSceneMode__cordl_bool_i32_0(resourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, loadMode: crate::UnityEngine::SceneManagement::LoadSceneMode, activateOnLoad: bool, priority: i32) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance> = "ProvideScene";
            virtual(2) fn ProvideScene_LoadSceneParameters_SceneReleaseMode__cordl_bool_i32_2(resourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, loadSceneParameters: crate::UnityEngine::SceneManagement::LoadSceneParameters, releaseMode: crate::UnityEngine::ResourceManagement::ResourceProviders::SceneReleaseMode, activateOnLoad: bool, priority: i32) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance> = "ProvideScene";
            virtual(1) fn ProvideScene_LoadSceneParameters__cordl_bool_i32_1(resourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, loadSceneParameters: crate::UnityEngine::SceneManagement::LoadSceneParameters, activateOnLoad: bool, priority: i32) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance> = "ProvideScene";
            virtual(3) fn ReleaseScene(resourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, sceneLoadHandle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>;
        }
    }
}
