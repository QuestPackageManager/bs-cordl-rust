use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+ISceneProvider2")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "ISceneProvider2", feature = "UnityEngine+ResourceManagement+ResourceProviders+ISceneProvider2")]
    interface ISceneProvider2, contract = ISceneProvider2_Methods {
        implements {
            crate::UnityEngine::ResourceManagement::ResourceProviders::ISceneProvider,
        }
        methods {
            virtual(0) fn ReleaseScene(resourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, sceneLoadHandle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>, unloadOptions: crate::UnityEngine::SceneManagement::UnloadSceneOptions) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>;
        }
    }
}
