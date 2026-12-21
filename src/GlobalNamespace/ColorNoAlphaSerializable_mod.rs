use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorNoAlphaSerializable")]
cordl_type! {
    #[il2cpp("", "ColorNoAlphaSerializable", feature = "ColorNoAlphaSerializable")]
    struct ColorNoAlphaSerializable {
        implements {
            crate::LiteNetLib::Utils::INetSerializable,
            crate::System::IEquatable_1<crate::GlobalNamespace::ColorNoAlphaSerializable>,
        }
        fields {
            pub _color: crate::UnityEngine::Color,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Equals_ColorNoAlphaSerializable0(other: crate::GlobalNamespace::ColorNoAlphaSerializable) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(color: crate::UnityEngine::Color) = ".ctor";
            static fn op_Implicit_Color1(c: crate::UnityEngine::Color) -> crate::GlobalNamespace::ColorNoAlphaSerializable = "op_Implicit";
            static fn op_Implicit_ColorNoAlphaSerializable0(c: crate::GlobalNamespace::ColorNoAlphaSerializable) -> crate::UnityEngine::Color = "op_Implicit";
        }
    }
}
