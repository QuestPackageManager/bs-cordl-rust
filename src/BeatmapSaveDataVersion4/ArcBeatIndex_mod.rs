use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+ArcBeatIndex")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "ArcBeatIndex", feature = "BeatmapSaveDataVersion4+ArcBeatIndex")]
    class ArcBeatIndex: __il::Il2CppObject {
        implements {
            crate::BeatmapSaveDataCommon::IBeat,
            crate::System::IComparable_1<__il::Gc<crate::BeatmapSaveDataCommon::IBeat>>,
        }
        fields {
            pub hb: f32,
            pub hi: i32,
            pub hr: i32,
            pub tb: f32,
            pub ti: i32,
            pub tr: i32,
            pub ai: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_beat() -> f32;
        }
    }
}
