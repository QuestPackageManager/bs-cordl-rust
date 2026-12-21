use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BPMChangeBeatmapEventData")]
cordl_type! {
    #[il2cpp("", "BPMChangeBeatmapEventData", feature = "BPMChangeBeatmapEventData")]
    class BPMChangeBeatmapEventData: crate::GlobalNamespace::BeatmapEventData, fields_at = 0x3c {
        fields {
            pub bpm: f32,
        }
        methods {
            virtual(6) fn GetCopy() -> __il::Gc<crate::GlobalNamespace::BeatmapDataItem>;
            virtual(8) fn GetDefault() -> __il::Gc<crate::GlobalNamespace::BeatmapEventData>;
            ctor fn New(_cordl_time: f32, bpm: f32);
            inst fn _ctor(_cordl_time: f32, bpm: f32) = ".ctor";
            inst fn get_nextSameTypeEventData() -> __il::Gc<crate::GlobalNamespace::BPMChangeBeatmapEventData>;
            inst fn get_previousSameTypeEventData() -> __il::Gc<crate::GlobalNamespace::BPMChangeBeatmapEventData>;
        }
    }
}
