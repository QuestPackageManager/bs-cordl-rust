use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StartupErrorFlowCoordinator")]
cordl_type! {
    #[il2cpp("", "StartupErrorFlowCoordinator", feature = "StartupErrorFlowCoordinator")]
    class StartupErrorFlowCoordinator: crate::HMUI::FlowCoordinator, marker = UnityObject {
        fields {
            pub _startupErrorViewController: __il::Gc<crate::GlobalNamespace::StartupErrorViewController>,
            pub _startupErrorSceneSetupData: __il::Gc<crate::GlobalNamespace::StartupErrorSceneSetupData>,
        }
        methods {
            virtual(4) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
