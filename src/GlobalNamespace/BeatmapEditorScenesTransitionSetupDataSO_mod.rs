use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapEditorScenesTransitionSetupDataSO")]
cordl_type! {
    #[il2cpp("", "BeatmapEditorScenesTransitionSetupDataSO", feature = "BeatmapEditorScenesTransitionSetupDataSO")]
    class BeatmapEditorScenesTransitionSetupDataSO: crate::GlobalNamespace::ScenesTransitionSetupDataSO {
        fields {
            pub didFinishEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapEditorScenesTransitionSetupDataSO>>>,
            pub _goStraightToEditor_k__BackingField: bool,
        }
        methods {
            inst fn Finish();
            inst fn Init(goStraightToEditor: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapEditorScenesTransitionSetupDataSO>>>);
            inst fn get_goStraightToEditor() -> bool;
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapEditorScenesTransitionSetupDataSO>>>);
            inst fn set_goStraightToEditor(value: bool);
        }
    }
}
