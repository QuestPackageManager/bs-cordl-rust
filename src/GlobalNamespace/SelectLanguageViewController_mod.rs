use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SelectLanguageViewController")]
cordl_type! {
    #[il2cpp("", "SelectLanguageViewController", feature = "SelectLanguageViewController")]
    class SelectLanguageViewController: crate::GlobalNamespace::CompletableViewController, marker = UnityObject {
        fields {
            pub _continueButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _languageSettingsController: __il::Gc<crate::GlobalNamespace::LanguageSettingsController>,
            pub didChangeLanguageEvent: __il::Gc<crate::System::Action_1<crate::BGLib::Polyglot::LocalizationLanguage>>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn HandleLanguageSettingsControllerOndropDownValueDidChange();
            ctor fn New();
            virtual(4) fn OnDestroy();
            inst fn _ctor() = ".ctor";
            inst fn add_didChangeLanguageEvent(value: __il::Gc<crate::System::Action_1<crate::BGLib::Polyglot::LocalizationLanguage>>);
            inst fn remove_didChangeLanguageEvent(value: __il::Gc<crate::System::Action_1<crate::BGLib::Polyglot::LocalizationLanguage>>);
        }
    }
}
