use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataAssetsModel")]
cordl_type! {
    #[il2cpp("", "BeatmapDataAssetsModel", feature = "BeatmapDataAssetsModel")]
    class BeatmapDataAssetsModel: __il::Il2CppObject {
        methods {
            static fn AssetBundleStreamingAssetsPathForAssetBundleName(assetBundleName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetAssetBundleNameForBeatmapLevel(levelID: __il::Gc<__il::Il2CppString>, version: crate::GlobalNamespace::BeatmapLevelDataVersion) -> __il::Gc<__il::Il2CppString>;
            static fn GetAssetBundleNameWithVersionForBeatmapLevelData(levelId: __il::Gc<__il::Il2CppString>, dataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, bundleVersion: i32) -> __il::Gc<__il::Il2CppString>;
            static fn GetAssetBundleStreamingAssetsPathForBeatmapLevelId(levelID: __il::Gc<__il::Il2CppString>, version: crate::GlobalNamespace::BeatmapLevelDataVersion) -> __il::Gc<__il::Il2CppString>;
            static fn GetBeatmapLevelAssetFilenameForBeatmapLevel(levelID: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetBeatmapLevelDataAssetFilenameForBeatmapLevel(levelID: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetBeatmapLevelDataAssetNameForBeatmapLevel(levelID: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetBeatmapLevelPackAssetFilename(packId: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
