use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameServerBrowserStackedController")]
cordl_type! {
    #[il2cpp("", "GameServerBrowserStackedController", feature = "GameServerBrowserStackedController")]
    class GameServerBrowserStackedController: crate::HMUI::StackedController, marker = UnityObject {
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
