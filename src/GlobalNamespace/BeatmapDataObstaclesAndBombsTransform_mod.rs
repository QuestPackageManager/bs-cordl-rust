use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataObstaclesAndBombsTransform")]
cordl_type! {
    #[il2cpp("", "BeatmapDataObstaclesAndBombsTransform", feature = "BeatmapDataObstaclesAndBombsTransform")]
    class BeatmapDataObstaclesAndBombsTransform: __il::Il2CppObject {
        methods {
            static fn CreateTransformedData(beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>, enabledObstaclesType: crate::GlobalNamespace::GameplayModifiers_EnabledObstacleType, noBombs: bool) -> __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>;
            static fn ShouldUseBeatmapDataItem(beatmapDataItem: __il::Gc<crate::GlobalNamespace::BeatmapDataItem>, enabledObstaclesType: crate::GlobalNamespace::GameplayModifiers_EnabledObstacleType, noBombs: bool) -> bool;
        }
    }
}
