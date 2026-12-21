use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MenuSceneSetup")]
cordl_type! {
    #[il2cpp("", "MenuSceneSetup", feature = "MenuSceneSetup")]
    class MenuSceneSetup: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _rootFlowCoordinator: __il::Gc<crate::HMUI::FlowCoordinator>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
            pub _hierarchyManager: __il::Gc<crate::HMUI::HierarchyManager>,
        }
        methods {
            ctor fn New();
            inst fn Start() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
        }
    }
}
