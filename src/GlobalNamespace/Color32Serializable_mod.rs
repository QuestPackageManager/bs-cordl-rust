use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Color32Serializable")]
cordl_type! {
    #[il2cpp("", "Color32Serializable", feature = "Color32Serializable")]
    struct Color32Serializable {
        implements {
            crate::LiteNetLib::Utils::INetSerializable,
            crate::System::IEquatable_1<crate::GlobalNamespace::Color32Serializable>,
        }
        fields {
            pub _color: crate::UnityEngine::Color32,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Equals_Color32Serializable0(other: crate::GlobalNamespace::Color32Serializable) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(color: crate::UnityEngine::Color32) = ".ctor";
            static fn op_Implicit_Color32Serializable0(c: crate::GlobalNamespace::Color32Serializable) -> crate::UnityEngine::Color32 = "op_Implicit";
            static fn op_Implicit_Color32_1(c: crate::UnityEngine::Color32) -> crate::GlobalNamespace::Color32Serializable = "op_Implicit";
        }
    }
}
