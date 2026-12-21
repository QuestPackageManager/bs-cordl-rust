use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RecordingToolScenesTransitionSetupDataSO")]
cordl_type! {
    #[il2cpp("", "RecordingToolScenesTransitionSetupDataSO", feature = "RecordingToolScenesTransitionSetupDataSO")]
    class RecordingToolScenesTransitionSetupDataSO: crate::GlobalNamespace::ScenesTransitionSetupDataSO {
        methods {
            inst fn Init(recordingToolSceneSetupData: __il::Gc<crate::GlobalNamespace::RecordingToolSceneSetupData>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
