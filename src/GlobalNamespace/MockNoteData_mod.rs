use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockNoteData")]
cordl_type! {
    #[il2cpp("", "MockNoteData", feature = "MockNoteData")]
    class MockNoteData: __il::Il2CppObject {
        fields {
            pub _time_k__BackingField: f32,
            pub _lineIndex_k__BackingField: i32,
            pub _gameplayType_k__BackingField: crate::GlobalNamespace::NoteData_GameplayType,
            pub _colorType_k__BackingField: crate::GlobalNamespace::ColorType,
            pub _cutDirection_k__BackingField: crate::GlobalNamespace::NoteCutDirection,
            pub _noteLineLayer_k__BackingField: crate::GlobalNamespace::NoteLineLayer,
            pub _duration_k__BackingField: f32,
        }
        methods {
            virtual(4) fn Mirror(lineCount: i32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_colorType() -> crate::GlobalNamespace::ColorType;
            inst fn get_cutDirection() -> crate::GlobalNamespace::NoteCutDirection;
            inst fn get_duration() -> f32;
            inst fn get_gameplayType() -> crate::GlobalNamespace::NoteData_GameplayType;
            inst fn get_lineIndex() -> i32;
            inst fn get_noteLineLayer() -> crate::GlobalNamespace::NoteLineLayer;
            inst fn get_time() -> f32;
            inst fn set_colorType(value: crate::GlobalNamespace::ColorType);
            inst fn set_cutDirection(value: crate::GlobalNamespace::NoteCutDirection);
            inst fn set_duration(value: f32);
            inst fn set_gameplayType(value: crate::GlobalNamespace::NoteData_GameplayType);
            inst fn set_lineIndex(value: i32);
            inst fn set_noteLineLayer(value: crate::GlobalNamespace::NoteLineLayer);
            inst fn set_time(value: f32);
        }
    }
}
