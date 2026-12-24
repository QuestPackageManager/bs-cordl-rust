use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HelpNavigationController")]
cordl_type! {
    #[il2cpp("", "HelpNavigationController", feature = "HelpNavigationController")]
    class HelpNavigationController: crate::HMUI::NavigationController, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
