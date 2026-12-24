use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+Polyglot+Localization")]
cordl_type! {
    #[il2cpp("BGLib.Polyglot", "Localization", feature = "BGLib+Polyglot+Localization")]
    class Localization: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub supportedLanguages: __il::Gc<crate::System::Collections::Generic::List_1<crate::BGLib::Polyglot::LocalizationLanguage>>,
            pub selectedLanguage: crate::BGLib::Polyglot::LocalizationLanguage,
            pub fallbackLanguage: crate::BGLib::Polyglot::LocalizationLanguage,
        }
        methods {
            static fn Get(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn HasNoSupportedLanguage() -> bool;
            inst fn IsLanguageSupported(language: crate::BGLib::Polyglot::LocalizationLanguage) -> bool;
            ctor fn New();
            static fn NoDomainReloadInit();
            static fn SetSingletonInstance(model: __il::Gc<crate::BGLib::Polyglot::LocalizationModel>);
            inst fn _ctor() = ".ctor";
            inst fn get_FallbackLanguage() -> crate::BGLib::Polyglot::LocalizationLanguage;
            static fn get_Instance() -> __il::Gc<crate::BGLib::Polyglot::LocalizationModel>;
            inst fn get_SupportedLanguages() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::BGLib::Polyglot::LocalizationLanguage>>;
            inst fn get_selectedLanguageIndex() -> i32;
        }
    }
}
