use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+IntFxEventBaseData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "IntFxEventBaseData", feature = "BeatmapSaveDataVersion3+IntFxEventBaseData")]
    class IntFxEventBaseData: __il::Il2CppObject {
        fields {
            pub b: f32,
            pub p: i32,
            pub v: i32,
        }
        methods {
            ctor fn New(beat: f32, value: i32);
            inst fn _ctor(beat: f32, value: i32) = ".ctor";
            inst fn get_beat() -> f32;
            inst fn get_usePreviousEventValue() -> bool;
            inst fn get_value() -> i32;
        }
    }
}
