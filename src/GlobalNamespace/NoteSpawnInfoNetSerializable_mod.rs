use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteSpawnInfoNetSerializable")]
cordl_type! {
    #[il2cpp("", "NoteSpawnInfoNetSerializable", feature = "NoteSpawnInfoNetSerializable")]
    class NoteSpawnInfoNetSerializable: crate::GlobalNamespace::PoolableSerializable, fields_at = 0x14 {
        fields {
            pub _cordl_time: f32,
            pub beat: f32,
            pub lineIndex: i32,
            pub noteLineLayer: crate::GlobalNamespace::NoteLineLayer,
            pub beforeJumpNoteLineLayer: crate::GlobalNamespace::NoteLineLayer,
            pub gameplayType: crate::GlobalNamespace::NoteData_GameplayType,
            pub scoringType: crate::GlobalNamespace::NoteData_ScoringType,
            pub colorType: crate::GlobalNamespace::ColorType,
            pub cutDirection: crate::GlobalNamespace::NoteCutDirection,
            pub timeToNextColorNote: f32,
            pub timeToPrevColorNote: f32,
            pub flipLineIndex: i32,
            pub flipYSide: f32,
            pub moveStartOffset: crate::GlobalNamespace::Vector3Serializable,
            pub moveEndOffset: crate::GlobalNamespace::Vector3Serializable,
            pub jumpEndOffset: crate::GlobalNamespace::Vector3Serializable,
            pub gravityBase: f32,
            pub rotation: f32,
            pub cutDirectionAngleOffset: f32,
            pub cutSfxVolumeMultiplier: f32,
        }
        methods {
            virtual(11) fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Init(_cordl_time: f32, beat: f32, lineIndex: i32, noteLineLayer: crate::GlobalNamespace::NoteLineLayer, beforeJumpNoteLineLayer: crate::GlobalNamespace::NoteLineLayer, gameplayType: crate::GlobalNamespace::NoteData_GameplayType, scoringType: crate::GlobalNamespace::NoteData_ScoringType, colorType: crate::GlobalNamespace::ColorType, cutDirection: crate::GlobalNamespace::NoteCutDirection, timeToNextColorNote: f32, timeToPrevColorNote: f32, flipLineIndex: i32, flipYSide: f32, moveStartOffset: crate::UnityEngine::Vector3, moveEndOffset: crate::UnityEngine::Vector3, jumpEndOffset: crate::UnityEngine::Vector3, gravityBase: f32, rotation: f32, cutDirectionAngleOffset: f32, cutSfxVolumeMultiplier: f32) -> __il::Gc<crate::GlobalNamespace::NoteSpawnInfoNetSerializable>;
            ctor fn New();
            static fn Obtain() -> __il::Gc<crate::GlobalNamespace::NoteSpawnInfoNetSerializable>;
            virtual(10) fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
