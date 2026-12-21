use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LanguageFactory")]
cordl_type! {
    #[il2cpp("", "LanguageFactory", feature = "LanguageFactory")]
    class LanguageFactory: __il::Il2CppObject {
        implements {
            crate::Zenject::IFactory,
            crate::Zenject::IFactory_1<crate::BGLib::Polyglot::LocalizationLanguage>,
        }
        fields {
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>,
        }
        methods {
            inst fn Create() -> crate::BGLib::Polyglot::LocalizationLanguage;
            ctor fn New(playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>, settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>, platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>);
            inst fn _ctor(playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>, settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>, platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>) = ".ctor";
        }
    }
}
