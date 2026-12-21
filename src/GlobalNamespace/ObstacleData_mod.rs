use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ObstacleData")]
cordl_type! {
    #[il2cpp("", "ObstacleData", feature = "ObstacleData")]
    class ObstacleData: crate::GlobalNamespace::BeatmapObjectData {
        fields {
            pub _endBeat_k__BackingField: f32,
            pub _lineIndex_k__BackingField: i32,
            pub _lineLayer_k__BackingField: crate::GlobalNamespace::NoteLineLayer,
            pub _duration_k__BackingField: f32,
            pub _width_k__BackingField: i32,
            pub _height_k__BackingField: i32,
        }
        methods {
            virtual(6) fn GetCopy() -> __il::Gc<crate::GlobalNamespace::BeatmapDataItem>;
            virtual(8) fn Mirror(lineCount: i32);
            ctor fn New(_cordl_time: f32, startBeat: f32, endBeat: f32, rotation: i32, lineIndex: i32, lineLayer: crate::GlobalNamespace::NoteLineLayer, duration: f32, width: i32, height: i32);
            inst fn UpdateDuration(duration: f32);
            inst fn _ctor(_cordl_time: f32, startBeat: f32, endBeat: f32, rotation: i32, lineIndex: i32, lineLayer: crate::GlobalNamespace::NoteLineLayer, duration: f32, width: i32, height: i32) = ".ctor";
            inst fn get_duration() -> f32;
            inst fn get_endBeat() -> f32;
            inst fn get_height() -> i32;
            inst fn get_lineIndex() -> i32;
            inst fn get_lineLayer() -> crate::GlobalNamespace::NoteLineLayer;
            inst fn get_width() -> i32;
            inst fn set_duration(value: f32);
            inst fn set_endBeat(value: f32);
            inst fn set_height(value: i32);
            inst fn set_lineIndex(value: i32);
            inst fn set_lineLayer(value: crate::GlobalNamespace::NoteLineLayer);
            inst fn set_width(value: i32);
        }
    }
}
