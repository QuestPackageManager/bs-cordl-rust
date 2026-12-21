use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelSaveDataVersion4+BpmData")]
cordl_type! {
    #[il2cpp("BeatmapLevelSaveDataVersion4", "BpmData", feature = "BeatmapLevelSaveDataVersion4+BpmData")]
    class BpmData: __il::Il2CppObject {
        implements {
            crate::BeatmapSaveDataCommon::IBeat,
            crate::System::IComparable_1<__il::Gc<crate::BeatmapSaveDataCommon::IBeat>>,
        }
        fields {
            pub si: i32,
            pub ei: i32,
            pub sb: f32,
            pub eb: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_beat() -> f32;
        }
    }
}
