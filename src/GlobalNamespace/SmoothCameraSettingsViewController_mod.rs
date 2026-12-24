use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SmoothCameraSettingsViewController")]
cordl_type! {
    #[il2cpp("", "SmoothCameraSettingsViewController", feature = "SmoothCameraSettingsViewController")]
    class SmoothCameraSettingsViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _enabledToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _fovSettingsList: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _toggleBinder: __il::Gc<crate::HMUI::ToggleBinder>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleEnabledChanged(newValue: bool);
            inst fn HandleFovChanged(controller: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>, newValue: f32);
            ctor fn New();
            virtual(4) fn OnDestroy();
            inst fn _ctor() = ".ctor";
        }
    }
}
