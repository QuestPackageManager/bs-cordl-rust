use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+SceneProvider")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "SceneProvider", feature = "UnityEngine+ResourceManagement+ResourceProviders+SceneProvider")]
    class SceneProvider: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ResourceManagement::ResourceProviders::ISceneProvider,
            crate::UnityEngine::ResourceManagement::ResourceProviders::ISceneProvider2,
        }
        types {
            #[cfg(feature = "UnityEngine+ResourceManagement+ResourceProviders+SceneProvider+SceneOp")]
            pub SceneOp = crate::UnityEngine::ResourceManagement::ResourceProviders::SceneProvider_SceneOp;
            #[cfg(feature = "UnityEngine+ResourceManagement+ResourceProviders+SceneProvider+UnloadSceneOp")]
            pub UnloadSceneOp = crate::UnityEngine::ResourceManagement::ResourceProviders::SceneProvider_UnloadSceneOp;
        }
        methods {
            ctor fn New();
            inst fn ProvideScene_LoadSceneMode__cordl_bool_i32_0(resourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, loadSceneMode: crate::UnityEngine::SceneManagement::LoadSceneMode, activateOnLoad: bool, priority: i32) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance> = "ProvideScene";
            inst fn ProvideScene_LoadSceneParameters_SceneReleaseMode__cordl_bool_i32_2(resourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, loadSceneParameters: crate::UnityEngine::SceneManagement::LoadSceneParameters, releaseMode: crate::UnityEngine::ResourceManagement::ResourceProviders::SceneReleaseMode, activateOnLoad: bool, priority: i32) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance> = "ProvideScene";
            inst fn ProvideScene_LoadSceneParameters__cordl_bool_i32_1(resourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, loadSceneParameters: crate::UnityEngine::SceneManagement::LoadSceneParameters, activateOnLoad: bool, priority: i32) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance> = "ProvideScene";
            inst fn ReleaseScene(resourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, sceneLoadHandle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>;
            inst fn UnityEngine_ResourceManagement_ResourceProviders_ISceneProvider2_ReleaseScene(resourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, sceneLoadHandle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>, unloadOptions: crate::UnityEngine::SceneManagement::UnloadSceneOptions) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance> = "UnityEngine.ResourceManagement.ResourceProviders.ISceneProvider2.ReleaseScene";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+SceneProvider+SceneOp"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "SceneProvider/SceneOp", feature = "UnityEngine+ResourceManagement+ResourceProviders+SceneProvider+SceneOp")]
    class SceneProvider_SceneOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationBase_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance> {
        implements {
            crate::UnityEngine::ResourceManagement::IUpdateReceiver,
        }
        fields {
            pub m_ActivateOnLoad: bool,
            pub m_Inst: crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance,
            pub m_Location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>,
            pub m_LoadSceneParameters: crate::UnityEngine::SceneManagement::LoadSceneParameters,
            pub m_ReleaseMode: crate::UnityEngine::ResourceManagement::ResourceProviders::SceneReleaseMode,
            pub m_Priority: i32,
            pub m_DepOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>>,
            pub m_ResourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>,
            pub m_provider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::ISceneProvider2>,
        }
        methods {
            virtual(29) fn Destroy();
            virtual(28) fn Execute();
            virtual(32) fn GetDependencies(deps: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            virtual(35) fn GetDownloadStatus(visited: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppObject>>>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::DownloadStatus;
            inst fn Init_LoadSceneMode__cordl_bool_i32_AsyncOperationHandle_1_0(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, loadSceneMode: crate::UnityEngine::SceneManagement::LoadSceneMode, activateOnLoad: bool, priority: i32, depOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>>) = "Init";
            inst fn Init_LoadSceneParameters_SceneReleaseMode__cordl_bool_i32_AsyncOperationHandle_1_1(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, loadSceneParameters: crate::UnityEngine::SceneManagement::LoadSceneParameters, releaseMode: crate::UnityEngine::ResourceManagement::ResourceProviders::SceneReleaseMode, activateOnLoad: bool, priority: i32, depOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>>) = "Init";
            inst fn InternalLoad(path: __il::Gc<__il::Il2CppString>, loadingFromBundle: bool, loadSceneParameters: crate::UnityEngine::SceneManagement::LoadSceneParameters) -> __il::Gc<crate::UnityEngine::AsyncOperation>;
            inst fn InternalLoadScene(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, loadingFromBundle: bool, loadSceneParameters: crate::UnityEngine::SceneManagement::LoadSceneParameters, activateOnLoad: bool, priority: i32) -> crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance;
            virtual(33) fn InvokeWaitForCompletion() -> bool;
            ctor fn New(rm: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, provider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::ISceneProvider2>);
            inst fn UnityEngine_ResourceManagement_IUpdateReceiver_Update(unscaledDeltaTime: f32) = "UnityEngine.ResourceManagement.IUpdateReceiver.Update";
            inst fn _ctor(rm: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, provider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::ISceneProvider2>) = ".ctor";
            virtual(31) fn get_DebugName() -> __il::Gc<__il::Il2CppString>;
            virtual(30) fn get_Progress() -> f32;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+SceneProvider+UnloadSceneOp"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "SceneProvider/UnloadSceneOp", feature = "UnityEngine+ResourceManagement+ResourceProviders+SceneProvider+UnloadSceneOp")]
    class SceneProvider_UnloadSceneOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationBase_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance> {
        fields {
            pub m_Instance: crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance,
            pub m_sceneLoadHandle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>,
            pub m_UnloadOptions: crate::UnityEngine::SceneManagement::UnloadSceneOptions,
        }
        methods {
            virtual(28) fn Execute();
            inst fn Init(sceneLoadHandle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>, options: crate::UnityEngine::SceneManagement::UnloadSceneOptions);
            virtual(33) fn InvokeWaitForCompletion() -> bool;
            ctor fn New();
            inst fn UnloadSceneCompleted(obj: __il::Gc<crate::UnityEngine::AsyncOperation>);
            inst fn _ctor() = ".ctor";
            virtual(30) fn get_Progress() -> f32;
        }
    }
}
