use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion4+ObstacleItemConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion4", "ObstacleItemConverter", feature = "BeatmapDataLoaderVersion4+ObstacleItemConverter")]
    class ObstacleItemConverter: crate::GlobalNamespace::BeatToTimeConverter {
        fields {
            pub _obstacles: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::Obstacle>>,
        }
        methods {
            inst fn Convert(index: __il::Gc<crate::BeatmapSaveDataVersion4::BeatmapBeatIndex>) -> __il::Gc<crate::GlobalNamespace::BeatmapObjectData>;
            ctor fn New(obstacles: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::Obstacle>>, bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>);
            inst fn _ctor(obstacles: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::Obstacle>>, bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>) = ".ctor";
        }
    }
}
