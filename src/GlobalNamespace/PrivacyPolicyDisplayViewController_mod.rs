use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PrivacyPolicyDisplayViewController")]
cordl_type! {
    #[il2cpp("", "PrivacyPolicyDisplayViewController", feature = "PrivacyPolicyDisplayViewController")]
    class PrivacyPolicyDisplayViewController: crate::HMUI::ViewController {
        fields {
            pub _textPageScrollView: __il::Gc<crate::HMUI::TextPageScrollView>,
            pub _localizedTextAsset: __il::Gc<crate::GlobalNamespace::LocalizedTextAsset>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
