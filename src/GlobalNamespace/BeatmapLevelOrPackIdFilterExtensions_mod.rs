use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelOrPackIdFilterExtensions")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelOrPackIdFilterExtensions", feature = "BeatmapLevelOrPackIdFilterExtensions")]
    class BeatmapLevelOrPackIdFilterExtensions: __il::Il2CppObject {
        methods {
            static fn ShouldAllowEmpty(filter: crate::GlobalNamespace::BeatmapLevelOrPackIdFilter) -> bool;
            static fn ShouldAllowLevels(filter: crate::GlobalNamespace::BeatmapLevelOrPackIdFilter) -> bool;
            static fn ShouldAllowPacks(filter: crate::GlobalNamespace::BeatmapLevelOrPackIdFilter) -> bool;
            static fn WithoutEmpty(filter: crate::GlobalNamespace::BeatmapLevelOrPackIdFilter) -> crate::GlobalNamespace::BeatmapLevelOrPackIdFilter;
        }
    }
}
