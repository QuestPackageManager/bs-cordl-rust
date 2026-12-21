use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion4+WaypointItemConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion4", "WaypointItemConverter", feature = "BeatmapDataLoaderVersion4+WaypointItemConverter")]
    class WaypointItemConverter: crate::GlobalNamespace::BeatToTimeConverter {
        fields {
            pub _waypoints: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::Waypoint>>,
        }
        methods {
            inst fn Convert(index: __il::Gc<crate::BeatmapSaveDataVersion4::BeatmapBeatIndex>) -> __il::Gc<crate::GlobalNamespace::BeatmapObjectData>;
            ctor fn New(waypoints: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::Waypoint>>, bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>);
            inst fn _ctor(waypoints: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::Waypoint>>, bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>) = ".ctor";
        }
    }
}
