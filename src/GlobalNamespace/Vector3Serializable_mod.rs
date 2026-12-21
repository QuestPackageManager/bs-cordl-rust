use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Vector3Serializable")]
cordl_type! {
    #[il2cpp("", "Vector3Serializable", feature = "Vector3Serializable")]
    struct Vector3Serializable {
        implements {
            crate::LiteNetLib::Utils::INetSerializable,
            crate::System::IEquatable_1<crate::GlobalNamespace::Vector3Serializable>,
        }
        fields {
            pub _x: i32,
            pub _y: i32,
            pub _z: i32,
        }
        methods {
            inst fn Approximately(other: crate::GlobalNamespace::Vector3Serializable) -> bool;
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Vector3Serializable0(other: crate::GlobalNamespace::Vector3Serializable) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetSize() -> i32;
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_NetDataReader1(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) = ".ctor";
            inst fn _ctor_Vector3_0(v: crate::UnityEngine::Vector3) = ".ctor";
            static fn op_Addition(a: crate::GlobalNamespace::Vector3Serializable, b: crate::GlobalNamespace::Vector3Serializable) -> crate::GlobalNamespace::Vector3Serializable;
            static fn op_Implicit_Vector3Serializable0(v: crate::GlobalNamespace::Vector3Serializable) -> crate::UnityEngine::Vector3 = "op_Implicit";
            static fn op_Implicit_Vector3_1(v: crate::UnityEngine::Vector3) -> crate::GlobalNamespace::Vector3Serializable = "op_Implicit";
            static fn op_Subtraction(a: crate::GlobalNamespace::Vector3Serializable, b: crate::GlobalNamespace::Vector3Serializable) -> crate::GlobalNamespace::Vector3Serializable;
        }
    }
}
