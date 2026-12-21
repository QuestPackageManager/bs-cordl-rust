use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+GameSettings+ControllerProfilesModel")]
cordl_type! {
    #[il2cpp("BeatSaber.GameSettings", "ControllerProfilesModel", feature = "BeatSaber+GameSettings+ControllerProfilesModel")]
    class ControllerProfilesModel: __il::Il2CppObject {
        implements {
            crate::Zenject::IInitializable,
        }
        fields {
            pub _fileModel: __il::Gc<crate::BeatSaber::GameSettings::ControllerProfileFileModel>,
            pub _xrSystemState: __il::Gc<crate::GlobalNamespace::IXRSystemState>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _selectedProfileIndex_k__BackingField: i32,
            pub onControllerProfilesUIEvent: __il::Gc<crate::System::Action_1<bool>>,
            pub _profiles: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::GameSettings::ControllerProfile>>>,
            pub _initialLoadCompletionSource: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<bool>>,
            pub _loadTask: __il::Gc<crate::System::Threading::Tasks::Task>,
        }
        consts {
            kCustomLocalizationKey: &'static str = "CONTROLLER_PROFILES_LABEL_CUSTOM";
            kCustomProfilesCount: i32 = 5i32;
            kDefaultLocalizationKey: &'static str = "CONTROLLER_PROFILES_LABEL_DEFAULT";
        }
        methods {
            inst fn ApplyCustomProfile(slotIndex: i32, saveData: __il::Gc<crate::BeatSaber::GameSettings::ControllerProfileSaveData>);
            inst fn GetBuiltInProfiles() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::BeatSaber::GameSettings::ControllerProfile>>>;
            inst fn GetControllerProfilesSaveData() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::BeatSaber::GameSettings::ControllerProfileSaveData>>>;
            static fn GetDefaultController() -> crate::BeatSaber::GameSettings::Controller;
            static fn GetDefaultControllersProfile(localizationKey: __il::Gc<__il::Il2CppString>, index: i32, modifiable: bool) -> __il::Gc<crate::BeatSaber::GameSettings::ControllerProfile>;
            inst fn GetDefaultCustomControllerProfile(profileIndex: i32) -> __il::Gc<crate::BeatSaber::GameSettings::ControllerProfile>;
            inst fn GetSelectedProfileIndexFromSettings(builtInProfilesCount: i32) -> i32;
            inst fn Initialize();
            inst fn LoadAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn LoadChainedAsync(previousLoad: __il::Gc<crate::System::Threading::Tasks::Task>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn OnControllerProfilesUI(opened: bool);
            inst fn RefreshControllersReference();
            inst fn SaveAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn UpdateSelectedProfile(newSelectedProfileIndex: i32, forceUpdate: bool);
            inst fn _ctor() = ".ctor";
            inst fn add_onControllerProfilesUIEvent(value: __il::Gc<crate::System::Action_1<bool>>);
            inst fn get_initialLoadCompleted() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn get_profiles() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatSaber::GameSettings::ControllerProfile>>>;
            inst fn get_selectedProfile() -> __il::Gc<crate::BeatSaber::GameSettings::ControllerProfile>;
            inst fn get_selectedProfileIndex() -> i32;
            inst fn remove_onControllerProfilesUIEvent(value: __il::Gc<crate::System::Action_1<bool>>);
            inst fn set_selectedProfileIndex(value: i32);
        }
    }
}
