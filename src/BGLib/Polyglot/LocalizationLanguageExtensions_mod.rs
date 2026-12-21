use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+Polyglot+LocalizationLanguageExtensions")]
cordl_type! {
    #[il2cpp("BGLib.Polyglot", "LocalizationLanguageExtensions", feature = "BGLib+Polyglot+LocalizationLanguageExtensions")]
    class LocalizationLanguageExtensions: __il::Il2CppObject {
        methods {
            static fn GetLanguageDirection(language: crate::BGLib::Polyglot::LocalizationLanguage) -> crate::BGLib::Polyglot::LanguageDirection;
            static fn ToCultureInfoName(language: crate::BGLib::Polyglot::LocalizationLanguage) -> __il::Gc<__il::Il2CppString>;
            static fn ToLocalizationLanguage_Il2CppString0(serializedName: __il::Gc<__il::Il2CppString>) -> crate::BGLib::Polyglot::LocalizationLanguage = "ToLocalizationLanguage";
            static fn ToLocalizationLanguage_SystemLanguage1(systemLanguage: crate::UnityEngine::SystemLanguage) -> crate::System::ValueTuple_2<bool, crate::BGLib::Polyglot::LocalizationLanguage> = "ToLocalizationLanguage";
            static fn ToSerializedName(language: crate::BGLib::Polyglot::LocalizationLanguage) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
