use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion4+IndexFilterConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion4", "IndexFilterConverter", feature = "BeatmapDataLoaderVersion4+IndexFilterConverter")]
    class IndexFilterConverter: __il::Il2CppObject {
        methods {
            static fn Convert(indexFilter: crate::BeatmapSaveDataVersion4::IndexFilter, groupSize: i32, shouldLogWarnings: bool) -> __il::Gc<crate::GlobalNamespace::IndexFilter>;
            static fn IsIndexFilterValid(indexFilter: crate::BeatmapSaveDataVersion4::IndexFilter, groupSize: i32) -> bool;
        }
    }
}
