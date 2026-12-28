use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+Polyglot+LocalizationModel")]
cordl_type! {
    #[il2cpp("BGLib.Polyglot", "LocalizationModel", feature = "BGLib+Polyglot+LocalizationModel")]
    class LocalizationModel: __il::Il2CppObject {
        fields {
            pub _localization: __il::Gc<crate::BGLib::Polyglot::Localization>,
            pub _inputFiles: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BGLib::Polyglot::LocalizationAsset>>>,
            pub _languageStrings: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>>>,
            pub _emptyList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub _selectedCulture: __il::Gc<crate::System::Globalization::CultureInfo>,
            pub _onChangeLanguage: __il::Gc<crate::System::Action_1<__il::Gc<crate::BGLib::Polyglot::LocalizationModel>>>,
        }
        consts {
            kDefaultLanguage: crate::BGLib::Polyglot::LocalizationLanguage = <crate::BGLib::Polyglot::LocalizationLanguage>::English;
        }
        methods {
            inst fn AddLocalizedString(key: __il::Gc<__il::Il2CppString>, values: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>);
            inst fn AddOnLocalizeEvent(localize: __il::Gc<crate::BGLib::Polyglot::ILocalize>);
            inst fn ApplyLocalizationContent(asset: __il::Gc<crate::UnityEngine::TextAsset>);
            inst fn Get(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetCultureInfo(language: crate::BGLib::Polyglot::LocalizationLanguage) -> __il::Gc<crate::System::Globalization::CultureInfo>;
            inst fn GetFormatOrKey(key: __il::Gc<__il::Il2CppString>, arguments: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetKeys() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            inst fn GetLanguagesContains(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>>>;
            inst fn GetLanguagesStartsWith(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>>>;
            inst fn GetLanguages_IReadOnlyList_1_1(key: __il::Gc<__il::Il2CppString>, languages: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::BGLib::Polyglot::LocalizationLanguage>>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>> = "GetLanguages";
            inst fn GetLanguages_Il2CppString0(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>> = "GetLanguages";
            inst fn GetOrKey(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn IsValueValid(currentString: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn KeyExist_Il2CppString0(key: __il::Gc<__il::Il2CppString>) -> bool = "KeyExist";
            inst fn KeyExist_LocalizationLanguage1(key: __il::Gc<__il::Il2CppString>, language: crate::BGLib::Polyglot::LocalizationLanguage) -> bool = "KeyExist";
            ctor fn New(localization: __il::Gc<crate::BGLib::Polyglot::Localization>, language: crate::BGLib::Polyglot::LocalizationLanguage, inputFiles: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BGLib::Polyglot::LocalizationAsset>>>);
            inst fn RemoveOnLocalizeEvent(localize: __il::Gc<crate::BGLib::Polyglot::ILocalize>);
            inst fn SelectLanguage(selected: i32);
            inst fn TryGet(key: __il::Gc<__il::Il2CppString>, language: crate::BGLib::Polyglot::LocalizationLanguage, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn _ctor(localization: __il::Gc<crate::BGLib::Polyglot::Localization>, language: crate::BGLib::Polyglot::LocalizationLanguage, inputFiles: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BGLib::Polyglot::LocalizationAsset>>>) = ".ctor";
            inst fn add__onChangeLanguage(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::BGLib::Polyglot::LocalizationModel>>>);
            inst fn get_SelectedCultureInfo() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            inst fn get_SelectedLanguage() -> crate::BGLib::Polyglot::LocalizationLanguage;
            inst fn get_englishLanguageNames() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_fallbackLanguage() -> crate::BGLib::Polyglot::LocalizationLanguage;
            inst fn get_inputFiles() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BGLib::Polyglot::LocalizationAsset>>>;
            inst fn get_localizedLanguageNames() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_selectedLanguageDirection() -> crate::BGLib::Polyglot::LanguageDirection;
            inst fn get_selectedLanguageIndex() -> i32;
            inst fn get_supportedLanguages() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::BGLib::Polyglot::LocalizationLanguage>>;
            inst fn remove__onChangeLanguage(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::BGLib::Polyglot::LocalizationModel>>>);
            inst fn set_SelectedCultureInfo(value: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn set_SelectedLanguage(value: crate::BGLib::Polyglot::LocalizationLanguage);
        }
    }
}
