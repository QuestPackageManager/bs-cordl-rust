use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameScenesManager")]
cordl_type! {
    #[il2cpp("", "GameScenesManager", feature = "GameScenesManager")]
    class GameScenesManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _zenjectSceneLoader: __il::Gc<crate::Zenject::ZenjectSceneLoader>,
            pub transitionDidStartEvent: __il::Gc<crate::System::Action_2<crate::GlobalNamespace::GameScenesManager_SceneTransitionType, f32>>,
            pub scenesWillBeDismissedAfterLoadEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>>>,
            pub beforeDismissingScenesEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>>>,
            pub transitionDidFinishEvent: __il::Gc<crate::System::Action_3<crate::GlobalNamespace::GameScenesManager_SceneTransitionType, __il::Gc<crate::GlobalNamespace::ScenesTransitionSetupData>, __il::Gc<crate::Zenject::DiContainer>>>,
            pub installEarlyBindingsEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::ScenesTransitionSetupData>, __il::Gc<crate::Zenject::DiContainer>>>,
            pub _currentSceneTransitionType: crate::GlobalNamespace::GameScenesManager_SceneTransitionType,
            pub _scenesStack: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::GameScenesManager_ScenesStackData>>>,
            pub _neverUnloadScenes: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
            pub _sceneNameToSceneOperationHandlesDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>>>,
            pub _preloadedSceneOperationHandles: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>>>,
        }
        consts {
            kEmptyTransitionSceneName: &'static str = "EmptyTransition";
            kLongTransitionLength: f32 = 1.3f32;
            kRootContainerGOName: &'static str = "RootContainer";
            kShortTransitionLength: f32 = 0.35f32;
            kStandardTransitionLength: f32 = 0.7f32;
        }
        types {
            #[cfg(feature = "GameScenesManager+SceneDismissType")]
            pub SceneDismissType = crate::GlobalNamespace::GameScenesManager_SceneDismissType;
            #[cfg(feature = "GameScenesManager+ScenePresentType")]
            pub ScenePresentType = crate::GlobalNamespace::GameScenesManager_ScenePresentType;
            #[cfg(feature = "GameScenesManager+SceneTransitionType")]
            pub SceneTransitionType = crate::GlobalNamespace::GameScenesManager_SceneTransitionType;
            #[cfg(feature = "GameScenesManager+ScenesStackData")]
            pub ScenesStackData = crate::GlobalNamespace::GameScenesManager_ScenesStackData;
        }
        methods {
            static fn ActivatePresentedSceneRootObjects(scenesToPresent: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>);
            inst fn ActivateScenes(scenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::ScenesTransitionSetupData>, minDuration: f32, afterMinDurationCallback: __il::Gc<crate::System::Action>, finishCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>);
            inst fn AppendScenes(scenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::ScenesTransitionSetupData>, activateScenes: bool, minDuration: f32, afterMinDurationCallback: __il::Gc<crate::System::Action>, finishCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>);
            inst fn AreAllScenesInStack(sceneNames: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>) -> bool;
            inst fn BackupToListAndDisableCurrentEventSystem(list: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::EventSystems::EventSystem>>>>);
            inst fn ClearAndOpenScenes(scenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::ScenesTransitionSetupData>, minDuration: f32, afterMinDurationCallback: __il::Gc<crate::System::Action>, finishCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>, unloadAllScenes: bool);
            inst fn DeactivateScenes(scenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::ScenesTransitionSetupData>, minDuration: f32, afterMinDurationCallback: __il::Gc<crate::System::Action>, finishCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>);
            inst fn GetCurrentlyLoadedSceneNames() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            inst fn IsAnySceneInStack(sceneNames: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>) -> bool;
            inst fn IsSceneActiveOrLoading(sceneName: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn IsSceneInStack(searchSceneName: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn IsSceneOnTop(sceneName: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn LoadOneScene(sceneName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn LoadSingleScene(sceneName: __il::Gc<__il::Il2CppString>);
            static fn Log(message: __il::Gc<__il::Il2CppString>);
            inst fn MarkSceneAsPersistent(sceneName: __il::Gc<__il::Il2CppString>);
            inst fn MoveGameObjectsFromContainerToSceneRoot(sceneName: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn PopScenes(minDuration: f32, afterMinDurationCallback: __il::Gc<crate::System::Action>, finishCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>);
            inst fn PreloadScene(sceneName: __il::Gc<__il::Il2CppString>);
            inst fn PushScenes(scenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::ScenesTransitionSetupData>, minDuration: f32, afterMinDurationCallback: __il::Gc<crate::System::Action>, finishCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>);
            inst fn PushScenesAsync(scenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::ScenesTransitionSetupData>, minDuration: f32, afterMinDurationCallback: __il::Gc<crate::System::Action>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::Zenject::DiContainer>>>;
            inst fn RegisterExternallyLoadedScene(sceneName: __il::Gc<__il::Il2CppString>, asyncOperationHandle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>);
            inst fn RemoveSceneFromStack(sceneName: __il::Gc<__il::Il2CppString>);
            inst fn RemoveScenes(scenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::ScenesTransitionSetupData>, minDuration: f32, afterMinDurationCallback: __il::Gc<crate::System::Action>, finishCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>);
            inst fn ReparentRootGameObjectsToDisabledGameObject(sceneName: __il::Gc<__il::Il2CppString>);
            inst fn ReplaceScenes(scenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::ScenesTransitionSetupData>, shouldReclaimMemory: bool, beforeNewScenesActivateRoutines: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::IEnumerator>>>, minDuration: f32, afterMinDurationCallback: __il::Gc<crate::System::Action>, finishCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>);
            inst fn ReplaceScenesAsync(scenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::ScenesTransitionSetupData>, shouldReclaimMemory: bool, beforeNewScenesActivateRoutines: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::IEnumerator>>>, minDuration: f32, afterMinDurationCallback: __il::Gc<crate::System::Action>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::Zenject::DiContainer>>>;
            inst fn ScenesTransitionCoroutine(newScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::ScenesTransitionSetupData>, scenesToPresent: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>, presentType: crate::GlobalNamespace::GameScenesManager_ScenePresentType, scenesToDismiss: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>, dismissType: crate::GlobalNamespace::GameScenesManager_SceneDismissType, minDuration: f32, canTriggerGarbageCollector: bool, afterMinDurationCallback: __il::Gc<crate::System::Action>, extraBindingsCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>, finishCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>, shouldReclaimMemory: bool) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn SetActiveRootObjectsInScenes(sceneNames: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>, value: bool);
            static fn ShouldUnloadUnusedAssets(scenesToDismiss: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>) -> bool;
            inst fn UnloadOneScene(sceneName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn UnloadSingleScene(sceneName: __il::Gc<__il::Il2CppString>);
            static fn WaitUntilTaskCompleted(task: __il::Gc<crate::System::Threading::Tasks::Task>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
            inst fn _get_waitUntilSceneTransitionFinish_b__28_0() -> bool = "<get_waitUntilSceneTransitionFinish>b__28_0";
            inst fn add_beforeDismissingScenesEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>>>);
            inst fn add_installEarlyBindingsEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::ScenesTransitionSetupData>, __il::Gc<crate::Zenject::DiContainer>>>);
            inst fn add_scenesWillBeDismissedAfterLoadEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>>>);
            inst fn add_transitionDidFinishEvent(value: __il::Gc<crate::System::Action_3<crate::GlobalNamespace::GameScenesManager_SceneTransitionType, __il::Gc<crate::GlobalNamespace::ScenesTransitionSetupData>, __il::Gc<crate::Zenject::DiContainer>>>);
            inst fn add_transitionDidStartEvent(value: __il::Gc<crate::System::Action_2<crate::GlobalNamespace::GameScenesManager_SceneTransitionType, f32>>);
            inst fn get_currentSceneTransitionType() -> crate::GlobalNamespace::GameScenesManager_SceneTransitionType;
            inst fn get_currentScenesContainer() -> __il::Gc<crate::Zenject::DiContainer>;
            inst fn get_isInTransition() -> bool;
            inst fn get_sceneNameToSceneOperationHandlesDictionary() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>>>;
            inst fn get_waitUntilSceneTransitionFinish() -> __il::Gc<crate::UnityEngine::WaitUntil>;
            inst fn remove_beforeDismissingScenesEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>>>);
            inst fn remove_installEarlyBindingsEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::ScenesTransitionSetupData>, __il::Gc<crate::Zenject::DiContainer>>>);
            inst fn remove_scenesWillBeDismissedAfterLoadEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>>>);
            inst fn remove_transitionDidFinishEvent(value: __il::Gc<crate::System::Action_3<crate::GlobalNamespace::GameScenesManager_SceneTransitionType, __il::Gc<crate::GlobalNamespace::ScenesTransitionSetupData>, __il::Gc<crate::Zenject::DiContainer>>>);
            inst fn remove_transitionDidStartEvent(value: __il::Gc<crate::System::Action_2<crate::GlobalNamespace::GameScenesManager_SceneTransitionType, f32>>);
        }
    }
}
#[cfg(feature = "cordl_class_GameScenesManager+SceneDismissType")]
cordl_type! {
    #[il2cpp("", "GameScenesManager/SceneDismissType")]
    enum GameScenesManager_SceneDismissType: i32 {
        Deactivate = 2i32,
        DoNotUnload = 0i32,
        Unload = 1i32,
    }
}
#[cfg(feature = "cordl_class_GameScenesManager+ScenePresentType")]
cordl_type! {
    #[il2cpp("", "GameScenesManager/ScenePresentType")]
    enum GameScenesManager_ScenePresentType: i32 {
        Activate = 3i32,
        DoNotLoad = 0i32,
        Load = 1i32,
        LoadAndDoNotActivate = 2i32,
    }
}
#[cfg(feature = "cordl_class_GameScenesManager+SceneTransitionType")]
cordl_type! {
    #[il2cpp("", "GameScenesManager/SceneTransitionType")]
    enum GameScenesManager_SceneTransitionType: i32 {
        Activate = 6i32,
        Append = 5i32,
        ClearAndOpen = 4i32,
        Deactivate = 8i32,
        None = 0i32,
        Pop = 2i32,
        Push = 1i32,
        Remove = 7i32,
        Replace = 3i32,
    }
}
#[cfg(feature = "cordl_class_GameScenesManager+ScenesStackData")]
cordl_type! {
    #[il2cpp("", "GameScenesManager/ScenesStackData", feature = "GameScenesManager+ScenesStackData")]
    class GameScenesManager_ScenesStackData: __il::Il2CppObject {
        fields {
            pub sceneNames: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub _container_k__BackingField: __il::Gc<crate::Zenject::DiContainer>,
        }
        methods {
            ctor fn New(sceneNames: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>);
            inst fn SetDiContainer(container: __il::Gc<crate::Zenject::DiContainer>);
            inst fn _ctor(sceneNames: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn get_container() -> __il::Gc<crate::Zenject::DiContainer>;
            inst fn set_container(value: __il::Gc<crate::Zenject::DiContainer>);
        }
    }
}
