use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SliderSpawnInfoNetSerializable")]
cordl_type! {
    #[il2cpp("", "SliderSpawnInfoNetSerializable", feature = "SliderSpawnInfoNetSerializable")]
    class SliderSpawnInfoNetSerializable: crate::GlobalNamespace::PoolableSerializable, fields_at = 0x14 {
        fields {
            pub colorType: crate::GlobalNamespace::ColorType,
            pub sliderType: crate::GlobalNamespace::SliderData_Type,
            pub hasHeadNote: bool,
            pub headTime: f32,
            pub headBeat: f32,
            pub headLineIndex: i32,
            pub headLineLayer: crate::GlobalNamespace::NoteLineLayer,
            pub headBeforeJumpLineLayer: crate::GlobalNamespace::NoteLineLayer,
            pub headControlPointLengthMultiplier: f32,
            pub headCutDirection: crate::GlobalNamespace::NoteCutDirection,
            pub headCutDirectionAngleOffset: f32,
            pub hasTailNote: bool,
            pub tailTime: f32,
            pub tailLineIndex: i32,
            pub tailLineLayer: crate::GlobalNamespace::NoteLineLayer,
            pub tailBeforeJumpLineLayer: crate::GlobalNamespace::NoteLineLayer,
            pub tailControlPointLengthMultiplier: f32,
            pub tailCutDirection: crate::GlobalNamespace::NoteCutDirection,
            pub tailCutDirectionAngleOffset: f32,
            pub midAnchorMode: crate::GlobalNamespace::SliderMidAnchorMode,
            pub sliceCount: i32,
            pub squishAmount: f32,
            pub headNoteOffset: crate::GlobalNamespace::Vector3Serializable,
            pub headGravityBase: f32,
            pub tailNoteOffset: crate::GlobalNamespace::Vector3Serializable,
            pub tailGravityBase: f32,
            pub rotation: f32,
        }
        methods {
            virtual(11) fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Init(colorType: crate::GlobalNamespace::ColorType, sliderType: crate::GlobalNamespace::SliderData_Type, hasHeadNote: bool, headTime: f32, headBeat: f32, headLineIndex: i32, headLineLayer: crate::GlobalNamespace::NoteLineLayer, headBeforeJumpLineLayer: crate::GlobalNamespace::NoteLineLayer, headControlPointLengthMultiplier: f32, headCutDirection: crate::GlobalNamespace::NoteCutDirection, headCutDirectionAngleOffset: f32, hasTailNote: bool, tailTime: f32, tailLineIndex: i32, tailLineLayer: crate::GlobalNamespace::NoteLineLayer, tailBeforeJumpLineLayer: crate::GlobalNamespace::NoteLineLayer, tailControlPointLengthMultiplier: f32, tailCutDirection: crate::GlobalNamespace::NoteCutDirection, tailCutDirectionAngleOffset: f32, midAnchorMode: crate::GlobalNamespace::SliderMidAnchorMode, sliceCount: i32, squishAmount: f32, headNoteOffset: crate::UnityEngine::Vector3, headGravityBase: f32, tailNoteOffset: crate::UnityEngine::Vector3, tailGravityBase: f32, rotation: f32) -> __il::Gc<crate::GlobalNamespace::SliderSpawnInfoNetSerializable>;
            ctor fn New();
            static fn Obtain() -> __il::Gc<crate::GlobalNamespace::SliderSpawnInfoNetSerializable>;
            virtual(10) fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
