use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OtherSettingsViewController")]
cordl_type! {
    #[il2cpp("", "OtherSettingsViewController", feature = "OtherSettingsViewController")]
    class OtherSettingsViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _hideExplicitWarning: __il::Gc<crate::UnityEngine::GameObject>,
            pub _hideExplicitToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _pausePressDuration: __il::Gc<crate::GlobalNamespace::NamedIntListSettingsController>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _explicitToggleAvailable: bool,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleHideExplicitChanged(newValue: bool);
            inst fn HandlePausePressDurationChanged(newValue: i32);
            ctor fn New();
            inst fn UpdateExplicitContentHiddenWarningVisibility();
            inst fn _ctor() = ".ctor";
        }
    }
}
