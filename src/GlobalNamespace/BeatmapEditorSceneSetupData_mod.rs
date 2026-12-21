use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapEditorSceneSetupData")]
cordl_type! {
    #[il2cpp("", "BeatmapEditorSceneSetupData", feature = "BeatmapEditorSceneSetupData")]
    class BeatmapEditorSceneSetupData: crate::GlobalNamespace::SceneSetupData {
        fields {
            pub goStraightToEditor: bool,
            pub projectPath: __il::Gc<__il::Il2CppString>,
            pub ignoreTempFolder: bool,
            pub startLevel: crate::System::Nullable_1<crate::System::ValueTuple_2<crate::GlobalNamespace::BeatmapCharacteristic, crate::GlobalNamespace::BeatmapDifficulty>>,
        }
        methods {
            ctor fn New(goStraightToEditor: bool, projectPath: __il::Gc<__il::Il2CppString>, ignoreTempFolder: bool, startLevel: crate::System::Nullable_1<crate::System::ValueTuple_2<crate::GlobalNamespace::BeatmapCharacteristic, crate::GlobalNamespace::BeatmapDifficulty>>);
            inst fn _ctor(goStraightToEditor: bool, projectPath: __il::Gc<__il::Il2CppString>, ignoreTempFolder: bool, startLevel: crate::System::Nullable_1<crate::System::ValueTuple_2<crate::GlobalNamespace::BeatmapCharacteristic, crate::GlobalNamespace::BeatmapDifficulty>>) = ".ctor";
        }
    }
}
