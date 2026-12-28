use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SettingsIO")]
cordl_type! {
    #[il2cpp("", "SettingsIO", feature = "SettingsIO")]
    class SettingsIO: __il::Il2CppObject {
        consts {
            kGraphicsSettingsPath: &'static str = "GraphicsSettings.json";
            kLegacySettingsPath: &'static str = "settings.cfg";
            kLegacyV2StoragePreference: crate::GlobalNamespace::StoragePreference = <crate::GlobalNamespace::StoragePreference>::Local;
            kMainSettingsPath: &'static str = "MainSettings.json";
            kSettingsPath: &'static str = "settings.ini";
            kStorageLoadPreference: crate::GlobalNamespace::StoragePreference = <crate::GlobalNamespace::StoragePreference>::Local;
            kStorageSavePreference: crate::GlobalNamespace::StoragePreference = <crate::GlobalNamespace::StoragePreference>::Local;
        }
        methods {
            static fn Decode(settings: __il::ByRefMut<crate::BeatSaber::Settings::Settings>, text: __il::Gc<__il::Il2CppString>) -> bool;
            static fn Encode(settings: __il::ByRef<crate::BeatSaber::Settings::Settings>) -> __il::Gc<__il::Il2CppString>;
            static fn Init();
            static fn Load(fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>, platform: crate::GlobalNamespace::HardwareCategory) -> crate::BeatSaber::Settings::Settings;
            static fn LoadAsync(fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>, platform: crate::GlobalNamespace::HardwareCategory) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::BeatSaber::Settings::Settings>>;
            static fn SaveAsync(fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>, settings: crate::BeatSaber::Settings::Settings) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            static fn WipeAsync(fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            static fn get_SettingsPath() -> __il::Gc<__il::Il2CppString>;
            static fn set_SettingsPath(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
