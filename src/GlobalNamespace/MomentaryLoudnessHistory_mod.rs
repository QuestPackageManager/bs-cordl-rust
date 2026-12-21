use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MomentaryLoudnessHistory")]
cordl_type! {
    #[il2cpp("", "MomentaryLoudnessHistory", feature = "MomentaryLoudnessHistory")]
    class MomentaryLoudnessHistory: __il::Il2CppObject {
        fields {
            pub _rmsValues: __il::Gc<__il::Il2CppArray<f32>>,
            pub _nextRmsIndex: i32,
            pub _historyFull: bool,
        }
        methods {
            inst fn Add(momentaryLoudness: f32);
            inst fn GetAverageLoudness() -> f32;
            ctor fn New(length: i32);
            inst fn _ctor(length: i32) = ".ctor";
        }
    }
}
