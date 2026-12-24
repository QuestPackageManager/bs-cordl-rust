use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PrivacyPolicyViewController")]
cordl_type! {
    #[il2cpp("", "PrivacyPolicyViewController", feature = "PrivacyPolicyViewController")]
    class PrivacyPolicyViewController: crate::GlobalNamespace::CompletableViewController, marker = UnityObject {
        fields {
            pub _okButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _iAcceptButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _privacyPolicyView: __il::Gc<crate::GlobalNamespace::PrivacyPolicyView>,
            pub _showIAcceptPrompt: bool,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn Init(showIAcceptPrompt: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
