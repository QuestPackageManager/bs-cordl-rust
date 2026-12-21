use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AppInit")]
cordl_type! {
    #[il2cpp("", "AppInit", feature = "AppInit")]
    class AppInit: crate::Zenject::MonoInstaller {
        fields {
            pub _cameraGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub _asyncSceneContext: __il::Gc<crate::BGLib::AppFlow::Initialization::AsyncSceneContext>,
            pub sceneSetupData: __il::Gc<crate::GlobalNamespace::AppInitScenesTransitionSetupDataSO_AppInitSceneSetupData>,
            pub _setupData: __il::Gc<crate::GlobalNamespace::AppInitSetupData>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
        }
        types {
            #[cfg(feature = "AppInit+AppStartType")]
            pub AppStartType = crate::GlobalNamespace::AppInit_AppStartType;
        }
        methods {
            inst fn Awake();
            inst fn GetAppStartType() -> crate::GlobalNamespace::AppInit_AppStartType;
            inst fn HandleBeforeDismissingScenes(scenes: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>);
            inst fn InitializeAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn OnDestroy();
            virtual(9) fn PreloadAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(10) fn RepeatableSetupAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn StartGameAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(11) fn TransitionToNextSceneAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _InitializeAsync_b__15_0() -> bool = "<InitializeAsync>b__15_0";
            inst fn _ctor() = ".ctor";
            inst fn get_asyncSceneContext() -> __il::Gc<crate::BGLib::AppFlow::Initialization::AsyncSceneContext>;
            inst fn get_gameScenesManager() -> __il::Gc<crate::GlobalNamespace::GameScenesManager>;
            inst fn get_isTestContext() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_AppInit+AppStartType")]
cordl_type! {
    #[il2cpp("", "AppInit/AppStartType")]
    enum AppInit_AppStartType: i32 {
        Default = 0i32,
        DirectlyToMenu = 1i32,
        MultiSceneEditor = 2i32,
    }
}
