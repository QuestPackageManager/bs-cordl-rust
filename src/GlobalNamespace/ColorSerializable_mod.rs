use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorSerializable")]
cordl_type! {
    #[il2cpp("", "ColorSerializable", feature = "ColorSerializable")]
    struct ColorSerializable {
        implements {
            crate::LiteNetLib::Utils::INetSerializable,
            crate::System::IEquatable_1<crate::GlobalNamespace::ColorSerializable>,
        }
        fields {
            pub _color: crate::UnityEngine::Color,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Equals_ColorSerializable0(other: crate::GlobalNamespace::ColorSerializable) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(color: crate::UnityEngine::Color) = ".ctor";
            static fn op_Implicit_Color1(c: crate::UnityEngine::Color) -> crate::GlobalNamespace::ColorSerializable = "op_Implicit";
            static fn op_Implicit_ColorSerializable0(c: crate::GlobalNamespace::ColorSerializable) -> crate::UnityEngine::Color = "op_Implicit";
        }
    }
}
