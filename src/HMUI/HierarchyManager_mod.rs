use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+HierarchyManager")]
cordl_type! {
    #[il2cpp("HMUI", "HierarchyManager", feature = "HMUI+HierarchyManager")]
    class HierarchyManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _screenSystem: __il::Gc<crate::HMUI::ScreenSystem>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
            pub _rootFlowCoordinator: __il::Gc<crate::HMUI::FlowCoordinator>,
        }
        methods {
            inst fn HandleBeforeDismissingScenes(_cordl__: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>);
            inst fn HandleSceneTransitionDidFinish(sceneTransitionType: crate::GlobalNamespace::GameScenesManager_SceneTransitionType, scenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::ScenesTransitionSetupData>, container: __il::Gc<crate::Zenject::DiContainer>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn StartWithFlowCoordinator(flowCoordinator: __il::Gc<crate::HMUI::FlowCoordinator>);
            inst fn _ctor() = ".ctor";
        }
    }
}
