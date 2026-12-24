use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PrivacyPolicyView")]
cordl_type! {
    #[il2cpp("", "PrivacyPolicyView", feature = "PrivacyPolicyView")]
    class PrivacyPolicyView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _openLinkButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _privacyPolicyTextMesh: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _linkWasOpenedMessageTextMesh: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _localizedTextAsset: __il::Gc<crate::GlobalNamespace::LocalizedTextAsset>,
            pub _koreanLocalizedTextAsset: __il::Gc<crate::GlobalNamespace::LocalizedTextAsset>,
            pub _popupMessageLocalizationKey: __il::Gc<__il::Il2CppString>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
        }
        consts {
            kPrivacyPolicyURL: &'static str = "https://www.meta.com/legal/privacy-policy/";
        }
        types {
            #[cfg(feature = "PrivacyPolicyView+LinkState")]
            pub LinkState = crate::GlobalNamespace::PrivacyPolicyView_LinkState;
        }
        methods {
            inst fn Activate(buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>, firstActivation: bool);
            ctor fn New();
            inst fn OnApplicationFocus(focus: bool);
            inst fn OpenLink();
            inst fn SetLinkState(linkState: crate::GlobalNamespace::PrivacyPolicyView_LinkState);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PrivacyPolicyView+LinkState")]
cordl_type! {
    #[il2cpp("", "PrivacyPolicyView/LinkState")]
    enum PrivacyPolicyView_LinkState: i32 {
        Display = 0i32,
        Opened = 1i32,
    }
}
