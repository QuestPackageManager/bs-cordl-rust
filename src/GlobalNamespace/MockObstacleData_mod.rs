use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockObstacleData")]
cordl_type! {
    #[il2cpp("", "MockObstacleData", feature = "MockObstacleData")]
    class MockObstacleData: __il::Il2CppObject {
        fields {
            pub _time_k__BackingField: f32,
            pub _lineIndex_k__BackingField: i32,
            pub _lineLayer_k__BackingField: crate::GlobalNamespace::NoteLineLayer,
            pub _duration_k__BackingField: f32,
            pub _width_k__BackingField: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_duration() -> f32;
            inst fn get_lineIndex() -> i32;
            inst fn get_lineLayer() -> crate::GlobalNamespace::NoteLineLayer;
            inst fn get_time() -> f32;
            inst fn get_width() -> i32;
            inst fn set_duration(value: f32);
            inst fn set_lineIndex(value: i32);
            inst fn set_lineLayer(value: crate::GlobalNamespace::NoteLineLayer);
            inst fn set_time(value: f32);
            inst fn set_width(value: i32);
        }
    }
}
