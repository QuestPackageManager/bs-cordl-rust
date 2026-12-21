use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteCutInfoNetSerializable")]
cordl_type! {
    #[il2cpp("", "NoteCutInfoNetSerializable", feature = "NoteCutInfoNetSerializable")]
    class NoteCutInfoNetSerializable: crate::GlobalNamespace::PoolableSerializable, fields_at = 0x14 {
        fields {
            pub saberSpeed: f32,
            pub cutWasOk: bool,
            pub saberDir: crate::GlobalNamespace::Vector3Serializable,
            pub cutPoint: crate::GlobalNamespace::Vector3Serializable,
            pub cutNormal: crate::GlobalNamespace::Vector3Serializable,
            pub notePosition: crate::GlobalNamespace::Vector3Serializable,
            pub noteScale: crate::GlobalNamespace::Vector3Serializable,
            pub noteRotation: crate::GlobalNamespace::QuaternionSerializable,
            pub gameplayType: crate::GlobalNamespace::NoteData_GameplayType,
            pub colorType: crate::GlobalNamespace::ColorType,
            pub noteTime: f32,
            pub noteLineIndex: i32,
            pub lineLayer: crate::GlobalNamespace::NoteLineLayer,
            pub timeToNextColorNote: f32,
            pub moveVec: crate::GlobalNamespace::Vector3Serializable,
        }
        methods {
            virtual(11) fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Init_ByRef_NoteData_Quaternion_Vector3_0(noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>, noteData: __il::Gc<crate::GlobalNamespace::NoteData>, notePosition: crate::UnityEngine::Vector3, noteRotation: crate::UnityEngine::Quaternion, noteScale: crate::UnityEngine::Vector3, moveVec: crate::UnityEngine::Vector3) -> __il::Gc<crate::GlobalNamespace::NoteCutInfoNetSerializable> = "Init";
            inst fn Init_f32__cordl_bool_Vector3_NoteData_GameplayType_ColorType_NoteLineLayer_i32_f32_f32_Vector3_Quaternion_Vector3_Vector3_1(saberSpeed: f32, cutWasOk: bool, saberDir: crate::UnityEngine::Vector3, cutPoint: crate::UnityEngine::Vector3, cutNormal: crate::UnityEngine::Vector3, gameplayType: crate::GlobalNamespace::NoteData_GameplayType, colorType: crate::GlobalNamespace::ColorType, lineLayer: crate::GlobalNamespace::NoteLineLayer, noteLineIndex: i32, noteTime: f32, timeToNextColorNote: f32, notePosition: crate::UnityEngine::Vector3, noteRotation: crate::UnityEngine::Quaternion, noteScale: crate::UnityEngine::Vector3, moveVec: crate::UnityEngine::Vector3) -> __il::Gc<crate::GlobalNamespace::NoteCutInfoNetSerializable> = "Init";
            ctor fn New();
            static fn Obtain() -> __il::Gc<crate::GlobalNamespace::NoteCutInfoNetSerializable>;
            virtual(10) fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
