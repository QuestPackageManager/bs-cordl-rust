use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapObjectExecutionRating")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectExecutionRating", feature = "BeatmapObjectExecutionRating")]
    class BeatmapObjectExecutionRating: __il::Il2CppObject, contract = BeatmapObjectExecutionRating_Methods {
        fields {
            pub _time_k__BackingField: f32,
        }
        methods {
            ctor fn New(_cordl_time: f32);
            inst fn _ctor(_cordl_time: f32) = ".ctor";
            inst fn get_time() -> f32;
        }
    }
}
