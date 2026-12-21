use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RecordingToolSceneSetupData")]
cordl_type! {
    #[il2cpp("", "RecordingToolSceneSetupData", feature = "RecordingToolSceneSetupData")]
    class RecordingToolSceneSetupData: crate::GlobalNamespace::SceneSetupData {
        fields {
            pub taskCompletionSource: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<bool>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
