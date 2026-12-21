use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_WaypointData")]
cordl_type! {
    #[il2cpp("", "WaypointData", feature = "WaypointData")]
    class WaypointData: crate::GlobalNamespace::BeatmapObjectData {
        fields {
            pub _offsetDirection_k__BackingField: crate::GlobalNamespace::OffsetDirection,
            pub _lineIndex_k__BackingField: i32,
            pub _lineLayer_k__BackingField: crate::GlobalNamespace::NoteLineLayer,
        }
        methods {
            virtual(6) fn GetCopy() -> __il::Gc<crate::GlobalNamespace::BeatmapDataItem>;
            virtual(8) fn Mirror(lineCount: i32);
            inst fn MirrorTransformOffsetDirection();
            ctor fn New(_cordl_time: f32, beat: f32, rotation: i32, lineIndex: i32, lineLayer: crate::GlobalNamespace::NoteLineLayer, offsetDirection: crate::GlobalNamespace::OffsetDirection);
            inst fn _ctor(_cordl_time: f32, beat: f32, rotation: i32, lineIndex: i32, lineLayer: crate::GlobalNamespace::NoteLineLayer, offsetDirection: crate::GlobalNamespace::OffsetDirection) = ".ctor";
            inst fn get_lineIndex() -> i32;
            inst fn get_lineLayer() -> crate::GlobalNamespace::NoteLineLayer;
            inst fn get_offsetDirection() -> crate::GlobalNamespace::OffsetDirection;
            inst fn set_lineIndex(value: i32);
            inst fn set_lineLayer(value: crate::GlobalNamespace::NoteLineLayer);
            inst fn set_offsetDirection(value: crate::GlobalNamespace::OffsetDirection);
        }
    }
}
