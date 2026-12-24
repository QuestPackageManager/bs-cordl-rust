use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AppInit")]
cordl_type! {
    #[il2cpp("", "AppInit", feature = "AppInit")]
    class AppInit: crate::Zenject::MonoInstaller, contract = AppInit_Methods, marker = UnityObject {
        fields {
            pub _cameraGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub _asyncSceneContext: __il::Gc<crate::BGLib::AppFlow::Initialization::AsyncSceneContext>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
        }
        methods {
            inst fn Awake();
            inst fn HandleBeforeDismissingScenes(scenes: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>);
            inst fn InitializeAsync(container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn OnDestroy();
            abstract(9) fn PreInitializeAsync(container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            static fn Quit(exitCode: i32);
            abstract(10) fn RepeatableSetupAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn StartGameAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            abstract(11) fn TransitionToNextSceneAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _InitializeAsync_b__10_0() -> bool = "<InitializeAsync>b__10_0";
            inst fn _ctor() = ".ctor";
            inst fn get_asyncSceneContext() -> __il::Gc<crate::BGLib::AppFlow::Initialization::AsyncSceneContext>;
            inst fn get_gameScenesManager() -> __il::Gc<crate::GlobalNamespace::GameScenesManager>;
        }
    }
}
