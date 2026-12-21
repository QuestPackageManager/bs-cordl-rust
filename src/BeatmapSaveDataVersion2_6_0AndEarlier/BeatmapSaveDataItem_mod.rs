use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion2_6_0AndEarlier+BeatmapSaveDataItem")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion2_6_0AndEarlier", "BeatmapSaveDataItem", feature = "BeatmapSaveDataVersion2_6_0AndEarlier+BeatmapSaveDataItem")]
    class BeatmapSaveDataItem: __il::Il2CppObject {
        implements {
            crate::BeatmapSaveDataCommon::IBeat,
            crate::System::IComparable_1<__il::Gc<crate::BeatmapSaveDataCommon::IBeat>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_beat() -> f32;
            virtual(7) fn get_time() -> f32;
        }
    }
}
