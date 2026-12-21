use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapEditorSceneSetupData")]
cordl_type! {
    #[il2cpp("", "BeatmapEditorSceneSetupData", feature = "BeatmapEditorSceneSetupData")]
    class BeatmapEditorSceneSetupData: crate::GlobalNamespace::SceneSetupData {
        fields {
            pub _levelDirPath: __il::Gc<__il::Il2CppString>,
            pub _levelAssetPath: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(levelDirPath: __il::Gc<__il::Il2CppString>, levelAssetPath: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(levelDirPath: __il::Gc<__il::Il2CppString>, levelAssetPath: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_levelAssetPath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_levelDirPath() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
