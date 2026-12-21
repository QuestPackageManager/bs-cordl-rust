use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+BeatIndex")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "BeatIndex", feature = "BeatmapSaveDataVersion4+BeatIndex")]
    class BeatIndex: __il::Il2CppObject {
        implements {
            crate::BeatmapSaveDataCommon::IBeat,
            crate::System::IComparable_1<__il::Gc<crate::BeatmapSaveDataCommon::IBeat>>,
        }
        fields {
            pub b: f32,
            pub i: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_beat() -> f32;
        }
    }
}
