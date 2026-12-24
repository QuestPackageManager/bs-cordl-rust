use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PrivacyPolicyDisplayViewController")]
cordl_type! {
    #[il2cpp("", "PrivacyPolicyDisplayViewController", feature = "PrivacyPolicyDisplayViewController")]
    class PrivacyPolicyDisplayViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _privacyPolicyView: __il::Gc<crate::GlobalNamespace::PrivacyPolicyView>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
