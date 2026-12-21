use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapEditorScenesTransitionSetupData")]
cordl_type! {
    #[il2cpp("", "BeatmapEditorScenesTransitionSetupData", feature = "BeatmapEditorScenesTransitionSetupData")]
    class BeatmapEditorScenesTransitionSetupData: crate::GlobalNamespace::ScenesTransitionSetupData {
        fields {
            pub didFinishEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapEditorScenesTransitionSetupData>>>,
        }
        methods {
            inst fn Finish();
            inst fn Init(goStraightToEditor: bool, projectPath: __il::Gc<__il::Il2CppString>, ignoreTempFolder: bool, startLevel: crate::System::Nullable_1<crate::System::ValueTuple_2<crate::GlobalNamespace::BeatmapCharacteristic, crate::GlobalNamespace::BeatmapDifficulty>>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapEditorScenesTransitionSetupData>>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapEditorScenesTransitionSetupData>>>);
        }
    }
}
