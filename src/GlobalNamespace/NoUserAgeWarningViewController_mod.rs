use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoUserAgeWarningViewController")]
cordl_type! {
    #[il2cpp("", "NoUserAgeWarningViewController", feature = "NoUserAgeWarningViewController")]
    class NoUserAgeWarningViewController: crate::GlobalNamespace::CompletableViewController, marker = UnityObject {
        fields {
            pub _confirmButton: __il::Gc<crate::UnityEngine::UI::Button>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
