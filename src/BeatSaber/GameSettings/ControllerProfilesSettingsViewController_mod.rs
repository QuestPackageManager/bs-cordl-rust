use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+GameSettings+ControllerProfilesSettingsViewController")]
cordl_type! {
    #[il2cpp("BeatSaber.GameSettings", "ControllerProfilesSettingsViewController", feature = "BeatSaber+GameSettings+ControllerProfilesSettingsViewController")]
    class ControllerProfilesSettingsViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _profilesDropdown: __il::Gc<crate::HMUI::SimpleTextDropdown>,
            pub _handlingToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _interactableCanvasGroups: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::CanvasGroup>>>,
            pub _transformSettingsViewControllers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::GameSettings::ControllersTransformSettings>>>,
            pub _buttonsContainer: __il::Gc<crate::UnityEngine::GameObject>,
            pub _copyFromLeftButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _copyFromRightButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _copyFromProfileButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _profileModel: __il::Gc<crate::BeatSaber::GameSettings::ControllerProfilesModel>,
            pub _toggleBinder: __il::Gc<crate::HMUI::ToggleBinder>,
            pub onRequestSelectProfileToCopyFrom: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppArray<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, i32>>>>>,
        }
        methods {
            inst fn CopyFormLeftToRight();
            inst fn CopyFromRightToLeft();
            inst fn CopyProfileResponse(wasCanceled: bool, selectedDropdownIndex: i32);
            inst fn CopyValuesFromOtherProfile(otherProfileIndex: i32);
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            static fn GetControllerProfileDisplayName(profile: __il::Gc<crate::BeatSaber::GameSettings::ControllerProfile>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetSelectedProfile() -> __il::Gc<crate::BeatSaber::GameSettings::ControllerProfile>;
            inst fn HandlingToggleChanged(value: bool);
            ctor fn New();
            inst fn ProfileSelected(view: __il::Gc<crate::HMUI::DropdownWithTableView>, index: i32);
            inst fn RefreshView();
            inst fn ShowCopyFromProfile();
            inst fn _ctor() = ".ctor";
            inst fn add_onRequestSelectProfileToCopyFrom(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppArray<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, i32>>>>>);
            inst fn remove_onRequestSelectProfileToCopyFrom(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppArray<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, i32>>>>>);
        }
    }
}
