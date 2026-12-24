use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DebugSettingsViewController")]
cordl_type! {
    #[il2cpp("", "DebugSettingsViewController", feature = "DebugSettingsViewController")]
    class DebugSettingsViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _fpsCounter: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _fpsRecorder: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _memoryTracker: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _showBeatmapLevelVersions: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _disableVRTrackingInAutoplay: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleDisableVRTrackingInAutoplayChanged(newValue: bool);
            inst fn HandleFpsCounterChanged(newValue: bool);
            inst fn HandleFpsRecorderChanged(newValue: bool);
            inst fn HandleMemoryTrackerChanged(newValue: bool);
            inst fn HandleShowBeatmapLevelVersionsChanged(newValue: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
