use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+EventBoxGroup")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "EventBoxGroup", feature = "BeatmapSaveDataVersion4+EventBoxGroup")]
    class EventBoxGroup: __il::Il2CppObject {
        implements {
            crate::BeatmapSaveDataCommon::IBeat,
            crate::System::IComparable_1<__il::Gc<crate::BeatmapSaveDataCommon::IBeat>>,
        }
        fields {
            pub t: crate::BeatmapSaveDataVersion4::EventBoxGroupType,
            pub g: i32,
            pub b: f32,
            pub e: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::EventBox>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_beat() -> f32;
        }
    }
}
