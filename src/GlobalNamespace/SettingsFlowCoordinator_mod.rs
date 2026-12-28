use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SettingsFlowCoordinator")]
cordl_type! {
    #[il2cpp("", "SettingsFlowCoordinator", feature = "SettingsFlowCoordinator")]
    class SettingsFlowCoordinator: crate::HMUI::FlowCoordinator, marker = UnityObject {
        fields {
            pub didFinishEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::SettingsFlowCoordinator>, crate::GlobalNamespace::SettingsFlowCoordinator_FinishAction>>,
            pub _mainSettingsMenuViewController: __il::Gc<crate::GlobalNamespace::MainSettingsMenuViewController>,
            pub _settingsNavigationController: __il::Gc<crate::GlobalNamespace::SettingsNavigationController>,
            pub _controllerProfilesModel: __il::Gc<crate::BeatSaber::GameSettings::ControllerProfilesModel>,
            pub fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _settingsApplicator: __il::Gc<crate::GlobalNamespace::SettingsApplicatorSO>,
            pub _controllerProfilesViewController: __il::Gc<crate::BeatSaber::GameSettings::ControllerProfilesSettingsViewController>,
            pub _dropdownDialogPromptViewController: __il::Gc<crate::GlobalNamespace::DropdownDialogPromptViewController>,
            pub _settingsChangeAnalytics: __il::Gc<crate::BeatSaber::Analytics::Settings::SettingsChangeAnalytics>,
            pub _undoSettings: crate::BeatSaber::Settings::Settings,
        }
        consts {
            kControllerProfilesCopyButtonLocalizationKey: &'static str = "CONTROLLER_PROFILES_BUTTON_COPY";
            kControllerProfilesCopyFromProfileButtonLocalizationKey: &'static str = "CONTROLLER_PROFILES_BUTTON_COPY_FROM_PROFILE";
            kControllerProfilesCopyFromProfileMessageLocalizationKey: &'static str = "CONTROLLER_PROFILES_LABEL_COPY_FROM_PROFILE_MESSAGE";
            kControllerProfilesSelectProfileLabelLocalizationKey: &'static str = "CONTROLLER_PROFILES_LABEL_SELECT_PROFILE";
            kTitleSettingsLocalizationKey: &'static str = "TITLE_SETTINGS";
        }
        types {
            #[cfg(feature = "SettingsFlowCoordinator+FinishAction")]
            pub FinishAction = crate::GlobalNamespace::SettingsFlowCoordinator_FinishAction;
        }
        methods {
            inst fn ApplySettingsAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn CancelSettingsAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(4) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(5) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleDidSelectSettingsSubMenu(settingsSubMenuInfo: __il::Gc<crate::GlobalNamespace::SettingsSubMenuInfo>, idx: i32);
            inst fn HandleRequestToSelectProfileToCopyFrom(profilesToCopyFrom: __il::Gc<__il::Il2CppArray<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, i32>>>);
            inst fn HandleSettingsNavigationControllerDidFinishAsync(finishAction: crate::GlobalNamespace::SettingsNavigationController_FinishAction);
            ctor fn New();
            inst fn ReplaceViewController(viewController: __il::Gc<crate::HMUI::ViewController>);
            inst fn ShowSecretViewController(viewController: __il::Gc<crate::HMUI::ViewController>);
            inst fn _HandleRequestToSelectProfileToCopyFrom_b__26_0(arguments: crate::System::ValueTuple_2<i32, i32>) = "<HandleRequestToSelectProfileToCopyFrom>b__26_0";
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::SettingsFlowCoordinator>, crate::GlobalNamespace::SettingsFlowCoordinator_FinishAction>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::SettingsFlowCoordinator>, crate::GlobalNamespace::SettingsFlowCoordinator_FinishAction>>);
        }
    }
}
#[cfg(feature = "cordl_class_SettingsFlowCoordinator+FinishAction")]
cordl_type! {
    #[il2cpp("", "SettingsFlowCoordinator/FinishAction")]
    enum SettingsFlowCoordinator_FinishAction: i32 {
        Cancel = 0i32,
        _cordl_Ok = 1i32 => "Ok",
        Apply = 2i32,
    }
}
