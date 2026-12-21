use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataObstaclesMergingTransform")]
cordl_type! {
    #[il2cpp("", "BeatmapDataObstaclesMergingTransform", feature = "BeatmapDataObstaclesMergingTransform")]
    class BeatmapDataObstaclesMergingTransform: __il::Il2CppObject {
        methods {
            static fn CanBeMerged(firstObstacle: __il::Gc<crate::GlobalNamespace::ObstacleData>, secondObstacle: __il::Gc<crate::GlobalNamespace::ObstacleData>) -> bool;
            static fn CreateTransformedData(beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>) -> __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>;
        }
    }
}
