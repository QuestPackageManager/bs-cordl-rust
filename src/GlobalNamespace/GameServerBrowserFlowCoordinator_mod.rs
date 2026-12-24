use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameServerBrowserFlowCoordinator")]
cordl_type! {
    #[il2cpp("", "GameServerBrowserFlowCoordinator", feature = "GameServerBrowserFlowCoordinator")]
    class GameServerBrowserFlowCoordinator: crate::HMUI::FlowCoordinator, marker = UnityObject {
        methods {
            virtual(4) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
