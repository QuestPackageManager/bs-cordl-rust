use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+BeatmapBeatIndex")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "BeatmapBeatIndex", feature = "BeatmapSaveDataVersion4+BeatmapBeatIndex")]
    class BeatmapBeatIndex: __il::Il2CppObject {
        implements {
            crate::BeatmapSaveDataCommon::IBeat,
            crate::System::IComparable_1<__il::Gc<crate::BeatmapSaveDataCommon::IBeat>>,
        }
        fields {
            pub b: f32,
            pub r: i32,
            pub i: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_beat() -> f32;
        }
    }
}
