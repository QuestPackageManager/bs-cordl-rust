use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ExplicitContentWarningViewController")]
cordl_type! {
    #[il2cpp("", "ExplicitContentWarningViewController", feature = "ExplicitContentWarningViewController")]
    class ExplicitContentWarningViewController: crate::GlobalNamespace::CompletableViewController_1<crate::GlobalNamespace::PlayerSensitivityFlag>, marker = UnityObject {
        fields {
            pub _toggleExplicit: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _continueButton: __il::Gc<crate::UnityEngine::UI::Button>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleClickedEvent();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
