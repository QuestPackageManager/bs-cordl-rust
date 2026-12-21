use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PrivacyPolicyNoticeView")]
cordl_type! {
    #[il2cpp("", "PrivacyPolicyNoticeView", feature = "PrivacyPolicyNoticeView")]
    class PrivacyPolicyNoticeView: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _openLinkButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _privacyPolicyNoticeTextMesh: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _linkWasOpenedMessageTextMesh: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _privacyPolicyNoticeLocalizationKey: __il::Gc<__il::Il2CppString>,
            pub _popupMessageLocalizationKey: __il::Gc<__il::Il2CppString>,
        }
        consts {
            kPrivacyPolicyURL: &'static str = "https://www.meta.com/legal/privacy-policy/";
        }
        methods {
            inst fn Activate(buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>, firstActivation: bool);
            ctor fn New();
            inst fn OnApplicationFocus(focus: bool);
            inst fn OpenLink();
            inst fn _ctor() = ".ctor";
        }
    }
}
