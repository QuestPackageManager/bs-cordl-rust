use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+BeatmapSaveDataItem")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "BeatmapSaveDataItem", feature = "BeatmapSaveDataVersion3+BeatmapSaveDataItem")]
    class BeatmapSaveDataItem: __il::Il2CppObject, contract = BeatmapSaveDataItem_Methods {
        implements {
            crate::BeatmapSaveDataCommon::IBeat,
            crate::System::IComparable_1<__il::Gc<crate::BeatmapSaveDataCommon::IBeat>>,
        }
        fields {
            pub b: f32,
        }
        methods {
            ctor fn New(beat: f32);
            inst fn _ctor(beat: f32) = ".ctor";
            inst fn get_beat() -> f32;
        }
    }
}
