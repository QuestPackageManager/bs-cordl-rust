use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteMissInfoNetSerializable")]
cordl_type! {
    #[il2cpp("", "NoteMissInfoNetSerializable", feature = "NoteMissInfoNetSerializable")]
    class NoteMissInfoNetSerializable: crate::GlobalNamespace::PoolableSerializable, fields_at = 0x14 {
        fields {
            pub _colorType_k__BackingField: crate::GlobalNamespace::ColorType,
            pub _noteTime_k__BackingField: f32,
            pub _noteLineIndex_k__BackingField: i32,
            pub _noteLineLayer_k__BackingField: crate::GlobalNamespace::NoteLineLayer,
        }
        methods {
            virtual(11) fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Init_ColorType_NoteLineLayer_i32_f32_1(colorType: crate::GlobalNamespace::ColorType, lineLayer: crate::GlobalNamespace::NoteLineLayer, noteLineIndex: i32, noteTime: f32) -> __il::Gc<crate::GlobalNamespace::NoteMissInfoNetSerializable> = "Init";
            inst fn Init_NoteData0(noteData: __il::Gc<crate::GlobalNamespace::NoteData>) -> __il::Gc<crate::GlobalNamespace::NoteMissInfoNetSerializable> = "Init";
            ctor fn New();
            static fn Obtain() -> __il::Gc<crate::GlobalNamespace::NoteMissInfoNetSerializable>;
            virtual(10) fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
            inst fn get_colorType() -> crate::GlobalNamespace::ColorType;
            inst fn get_noteLineIndex() -> i32;
            inst fn get_noteLineLayer() -> crate::GlobalNamespace::NoteLineLayer;
            inst fn get_noteTime() -> f32;
            inst fn set_colorType(value: crate::GlobalNamespace::ColorType);
            inst fn set_noteLineIndex(value: i32);
            inst fn set_noteLineLayer(value: crate::GlobalNamespace::NoteLineLayer);
            inst fn set_noteTime(value: f32);
        }
    }
}
