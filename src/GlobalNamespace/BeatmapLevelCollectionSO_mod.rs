use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelCollectionSO")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelCollectionSO", feature = "BeatmapLevelCollectionSO")]
    class BeatmapLevelCollectionSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _beatmapLevels: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelSO>>>,
        }
        methods {
            inst fn AddBeatmapLevel(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevelSO>);
            static fn Create() -> __il::Gc<crate::GlobalNamespace::BeatmapLevelCollectionSO>;
            ctor fn New();
            inst fn SortLevels();
            inst fn _ctor() = ".ctor";
            inst fn get_beatmapLevels() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelSO>>>;
        }
    }
}
