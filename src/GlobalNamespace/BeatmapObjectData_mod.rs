use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapObjectData")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectData", feature = "BeatmapObjectData")]
    class BeatmapObjectData: crate::GlobalNamespace::BeatmapDataItem, contract = BeatmapObjectData_Methods {
        fields {
            pub _beat_k__BackingField: f32,
            pub _rotation_k__BackingField: i32,
        }
        methods {
            abstract(8) fn Mirror(lineCount: i32);
            ctor fn New(_cordl_time: f32, beat: f32, rotation: i32, subtypeIdentifier: i32);
            inst fn _ctor(_cordl_time: f32, beat: f32, rotation: i32, subtypeIdentifier: i32) = ".ctor";
            inst fn get_beat() -> f32;
            inst fn get_rotation() -> i32;
            inst fn set_rotation(value: i32);
        }
    }
}
