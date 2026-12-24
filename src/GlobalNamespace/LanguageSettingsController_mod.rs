use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LanguageSettingsController")]
cordl_type! {
    #[il2cpp("", "LanguageSettingsController", feature = "LanguageSettingsController")]
    class LanguageSettingsController: crate::GlobalNamespace::DropdownSettingsController, marker = UnityObject {
        fields {
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _language: crate::BGLib::Polyglot::LocalizationLanguage,
        }
        methods {
            virtual(5) fn ApplyValue(idx: i32);
            virtual(4) fn GetInitValues(idx: __il::ByRefMut<i32>, numberOfElements: __il::ByRefMut<i32>) -> bool;
            ctor fn New();
            virtual(6) fn TextForValue(idx: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_language() -> crate::BGLib::Polyglot::LocalizationLanguage;
        }
    }
}
