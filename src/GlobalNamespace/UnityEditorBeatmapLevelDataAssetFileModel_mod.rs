use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditorBeatmapLevelDataAssetFileModel")]
cordl_type! {
    #[il2cpp("", "UnityEditorBeatmapLevelDataAssetFileModel", feature = "UnityEditorBeatmapLevelDataAssetFileModel")]
    class UnityEditorBeatmapLevelDataAssetFileModel: __il::Il2CppObject {
        methods {
            static fn LoadAllAssetsFromAssetDatabase<T>() -> __il::Gc<__il::Il2CppArray<T>>;
            static fn LoadBeatmapLevelDataFromAssetDatabase(levelId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::BeatmapLevelDataSO>;
            static fn LoadBeatmapLevelDataFromAssetDatabaseOrNull(levelId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::BeatmapLevelDataSO>;
            static fn LoadBeatmapLevelFromAssetDatabase(levelId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::BeatmapLevelSO>;
            static fn LoadBeatmapLevelPackFromAssetDatabase(packId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::BeatmapLevelPackSO>;
            static fn LoadUniqueAssetFromAssetDatabase<T>(filename: __il::Gc<__il::Il2CppString>) -> T;
            static fn LoadUniqueAssetFromAssetDatabaseOrNull<T>(filename: __il::Gc<__il::Il2CppString>) -> T;
        }
    }
}
