use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataCommon+IBeat")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataCommon", "IBeat", feature = "BeatmapSaveDataCommon+IBeat")]
    interface IBeat, contract = IBeat_Methods {
        implements {
            crate::System::IComparable_1<__il::Gc<crate::BeatmapSaveDataCommon::IBeat>>,
        }
        methods {
            virtual(1) fn System_IComparable_BeatmapSaveDataCommon_IBeat__CompareTo(other: __il::Gc<crate::BeatmapSaveDataCommon::IBeat>) -> i32 = "System.IComparable<BeatmapSaveDataCommon.IBeat>.CompareTo";
            virtual(0) fn get_beat() -> f32;
        }
    }
}
