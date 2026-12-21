use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PrivacyPolicyNoticeDisplayViewController")]
cordl_type! {
    #[il2cpp("", "PrivacyPolicyNoticeDisplayViewController", feature = "PrivacyPolicyNoticeDisplayViewController")]
    class PrivacyPolicyNoticeDisplayViewController: crate::HMUI::ViewController {
        fields {
            pub _privacyPolicyNoticeView: __il::Gc<crate::GlobalNamespace::PrivacyPolicyNoticeView>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
