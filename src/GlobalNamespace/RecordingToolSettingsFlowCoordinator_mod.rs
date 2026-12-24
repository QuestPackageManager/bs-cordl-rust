use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RecordingToolSettingsFlowCoordinator")]
cordl_type! {
    #[il2cpp("", "RecordingToolSettingsFlowCoordinator", feature = "RecordingToolSettingsFlowCoordinator")]
    class RecordingToolSettingsFlowCoordinator: crate::HMUI::FlowCoordinator, marker = UnityObject {
        fields {
            pub _recordingToolConfigViewController: __il::Gc<crate::GlobalNamespace::RecordingToolConfigViewController>,
            pub _recordingToolSettingsViewController: __il::Gc<crate::GlobalNamespace::RecordingToolSettingsViewController>,
            pub _recordingToolLoggingViewController: __il::Gc<crate::GlobalNamespace::RecordingToolLoggingViewController>,
            pub _recordingToolSceneSetupData: __il::Gc<crate::GlobalNamespace::RecordingToolSceneSetupData>,
        }
        methods {
            virtual(4) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(5) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleRecordingToolSettingsViewControllerDidFinish();
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
