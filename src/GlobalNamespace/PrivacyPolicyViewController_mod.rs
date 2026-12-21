use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PrivacyPolicyViewController")]
cordl_type! {
    #[il2cpp("", "PrivacyPolicyViewController", feature = "PrivacyPolicyViewController")]
    class PrivacyPolicyViewController: crate::GlobalNamespace::CompletableViewController {
        fields {
            pub _okButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _iAcceptButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _textPageScrollView: __il::Gc<crate::HMUI::TextPageScrollView>,
            pub _privacyPolicyLocalizedTextAsset: __il::Gc<crate::GlobalNamespace::LocalizedTextAsset>,
            pub _updateNoticeLocalizationKey: __il::Gc<__il::Il2CppString>,
            pub _showUpdate: bool,
            pub _showIAcceptPrompt: bool,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn Init(showUpdate: bool, showIAcceptPrompt: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
