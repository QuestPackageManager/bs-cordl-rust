use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapEditorGameplaySceneSetupData")]
cordl_type! {
    #[il2cpp("", "BeatmapEditorGameplaySceneSetupData", feature = "BeatmapEditorGameplaySceneSetupData")]
    class BeatmapEditorGameplaySceneSetupData: crate::GlobalNamespace::SceneSetupData {
        fields {
            pub data: crate::GlobalNamespace::BeatmapEditorStartTestLevelData,
        }
        methods {
            ctor fn New(data: __il::ByRef<crate::GlobalNamespace::BeatmapEditorStartTestLevelData>);
            inst fn _ctor(data: __il::ByRef<crate::GlobalNamespace::BeatmapEditorStartTestLevelData>) = ".ctor";
        }
    }
}
