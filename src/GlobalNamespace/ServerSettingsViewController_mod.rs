use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ServerSettingsViewController")]
cordl_type! {
    #[il2cpp("", "ServerSettingsViewController", feature = "ServerSettingsViewController")]
    class ServerSettingsViewController: crate::HMUI::ViewController {
        fields {
            pub _enabled: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _hostName: __il::Gc<crate::HMUI::InputFieldView>,
            pub _forceGameLift: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleEnabledChanged(newValue: bool);
            inst fn HandleForceGameliftChanged(newValue: bool);
            inst fn HandleHostnameChanged(inputView: __il::Gc<crate::HMUI::InputFieldView>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
