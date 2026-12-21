use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Vector4Serializable")]
cordl_type! {
    #[il2cpp("", "Vector4Serializable", feature = "Vector4Serializable")]
    struct Vector4Serializable {
        implements {
            crate::LiteNetLib::Utils::INetSerializable,
            crate::System::IEquatable_1<crate::GlobalNamespace::Vector4Serializable>,
        }
        fields {
            pub _x: i32,
            pub _y: i32,
            pub _z: i32,
            pub _w: i32,
        }
        methods {
            inst fn Approximately(other: crate::GlobalNamespace::Vector4Serializable) -> bool;
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Vector4Serializable0(other: crate::GlobalNamespace::Vector4Serializable) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetSize() -> i32;
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_NetDataReader1(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) = ".ctor";
            inst fn _ctor_Vector4_0(v: crate::UnityEngine::Vector4) = ".ctor";
            static fn op_Addition(a: crate::GlobalNamespace::Vector4Serializable, b: crate::GlobalNamespace::Vector4Serializable) -> crate::GlobalNamespace::Vector4Serializable;
            static fn op_Implicit_Vector4Serializable0(v: crate::GlobalNamespace::Vector4Serializable) -> crate::UnityEngine::Vector4 = "op_Implicit";
            static fn op_Implicit_Vector4_1(v: crate::UnityEngine::Vector4) -> crate::GlobalNamespace::Vector4Serializable = "op_Implicit";
            static fn op_Subtraction(a: crate::GlobalNamespace::Vector4Serializable, b: crate::GlobalNamespace::Vector4Serializable) -> crate::GlobalNamespace::Vector4Serializable;
        }
    }
}
