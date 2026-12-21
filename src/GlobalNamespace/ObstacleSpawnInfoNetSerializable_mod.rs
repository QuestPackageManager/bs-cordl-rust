use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ObstacleSpawnInfoNetSerializable")]
cordl_type! {
    #[il2cpp("", "ObstacleSpawnInfoNetSerializable", feature = "ObstacleSpawnInfoNetSerializable")]
    class ObstacleSpawnInfoNetSerializable: crate::GlobalNamespace::PoolableSerializable, fields_at = 0x14 {
        fields {
            pub _cordl_time: f32,
            pub startBeat: f32,
            pub endBeat: f32,
            pub lineIndex: i32,
            pub lineLayer: crate::GlobalNamespace::NoteLineLayer,
            pub duration: f32,
            pub width: i32,
            pub height: i32,
            pub moveOffset: crate::GlobalNamespace::Vector3Serializable,
            pub obstacleWidth: f32,
            pub obstacleHeight: f32,
            pub rotation: f32,
        }
        methods {
            virtual(11) fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Init(_cordl_time: f32, startBeat: f32, endBeat: f32, lineIndex: i32, lineLayer: crate::GlobalNamespace::NoteLineLayer, duration: f32, width: i32, height: i32, moveOffset: crate::UnityEngine::Vector3, obstacleWidth: f32, obstacleHeight: f32, rotation: f32) -> __il::Gc<crate::GlobalNamespace::ObstacleSpawnInfoNetSerializable>;
            ctor fn New();
            static fn Obtain() -> __il::Gc<crate::GlobalNamespace::ObstacleSpawnInfoNetSerializable>;
            virtual(10) fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
