use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelDataLoader")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelDataLoader", feature = "BeatmapLevelDataLoader")]
    class BeatmapLevelDataLoader: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _loadRequests: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::BeatmapLevelDataLoadRequest>>>,
        }
        methods {
            inst fn CheckBeatmapLevelDataFromAssetBundleExistsAsync(levelId: __il::Gc<__il::Il2CppString>, assetBundlePath: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn Dispose();
            inst fn LoadBeatmapLevelDataFromAssetBundleAsync(levelId: __il::Gc<__il::Il2CppString>, assetBundlePath: __il::Gc<__il::Il2CppString>, levelDataAssetName: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::IBeatmapLevelData>>>;
            ctor fn New();
            inst fn TryUnload(beatmapLevelId: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_loadRequestCount() -> i32;
        }
    }
}
