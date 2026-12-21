use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+ChainBeatIndex")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "ChainBeatIndex", feature = "BeatmapSaveDataVersion4+ChainBeatIndex")]
    class ChainBeatIndex: __il::Il2CppObject {
        implements {
            crate::BeatmapSaveDataCommon::IBeat,
            crate::System::IComparable_1<__il::Gc<crate::BeatmapSaveDataCommon::IBeat>>,
        }
        fields {
            pub hb: f32,
            pub hr: i32,
            pub tb: f32,
            pub tr: i32,
            pub i: i32,
            pub ci: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_beat() -> f32;
        }
    }
}
