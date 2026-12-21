use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteJumpSpeedEventData")]
cordl_type! {
    #[il2cpp("", "NoteJumpSpeedEventData", feature = "NoteJumpSpeedEventData")]
    class NoteJumpSpeedEventData: crate::GlobalNamespace::BeatmapEventData, fields_at = 0x3c {
        fields {
            pub _relativeNoteJumpSpeed_k__BackingField: f32,
            pub easeType: crate::GlobalNamespace::EaseType,
            pub usePreviousValue: bool,
        }
        methods {
            inst fn ChangeRelativeNoteJumpSpeed(value: f32);
            virtual(6) fn GetCopy() -> __il::Gc<crate::GlobalNamespace::BeatmapDataItem>;
            virtual(8) fn GetDefault() -> __il::Gc<crate::GlobalNamespace::BeatmapEventData>;
            ctor fn New(_cordl_time: f32, relativeNoteJumpSpeed: f32, easeType: crate::GlobalNamespace::EaseType, usePreviousValue: bool);
            inst fn _ctor(_cordl_time: f32, relativeNoteJumpSpeed: f32, easeType: crate::GlobalNamespace::EaseType, usePreviousValue: bool) = ".ctor";
            inst fn get_nextSameTypeEventData() -> __il::Gc<crate::GlobalNamespace::NoteJumpSpeedEventData>;
            inst fn get_previousSameTypeEventData() -> __il::Gc<crate::GlobalNamespace::NoteJumpSpeedEventData>;
            inst fn get_relativeNoteJumpSpeed() -> f32;
            inst fn set_relativeNoteJumpSpeed(value: f32);
        }
    }
}
