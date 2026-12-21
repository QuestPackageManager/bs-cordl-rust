use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+SceneProviderExtensions"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "SceneProviderExtensions", feature = "UnityEngine+ResourceManagement+ResourceProviders+SceneProviderExtensions")]
    class SceneProviderExtensions: __il::Il2CppObject {
        methods {
            static fn ReleaseScene(provider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::ISceneProvider>, resourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, sceneLoadHandle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>, unloadOptions: crate::UnityEngine::SceneManagement::UnloadSceneOptions) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>;
        }
    }
}
