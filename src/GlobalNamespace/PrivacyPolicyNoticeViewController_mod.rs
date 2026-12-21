use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PrivacyPolicyNoticeViewController")]
cordl_type! {
    #[il2cpp("", "PrivacyPolicyNoticeViewController", feature = "PrivacyPolicyNoticeViewController")]
    class PrivacyPolicyNoticeViewController: crate::GlobalNamespace::CompletableViewController {
        fields {
            pub _continueButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _privacyPolicyNoticeView: __il::Gc<crate::GlobalNamespace::PrivacyPolicyNoticeView>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
