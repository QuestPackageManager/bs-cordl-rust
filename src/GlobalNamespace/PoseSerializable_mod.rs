use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PoseSerializable")]
cordl_type! {
    #[il2cpp("", "PoseSerializable", feature = "PoseSerializable")]
    struct PoseSerializable {
        implements {
            crate::LiteNetLib::Utils::INetSerializable,
            crate::System::IEquatable_1<crate::GlobalNamespace::PoseSerializable>,
        }
        fields {
            pub position: crate::GlobalNamespace::Vector3Serializable,
            pub rotation: crate::GlobalNamespace::QuaternionSerializable,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_PoseSerializable0(other: crate::GlobalNamespace::PoseSerializable) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetSize() -> i32;
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(position: crate::GlobalNamespace::Vector3Serializable, rotation: crate::GlobalNamespace::QuaternionSerializable) = ".ctor";
            static fn get_identity() -> crate::GlobalNamespace::PoseSerializable;
            static fn op_Addition(a: crate::GlobalNamespace::PoseSerializable, b: crate::GlobalNamespace::PoseSerializable) -> crate::GlobalNamespace::PoseSerializable;
            static fn op_Implicit_Pose1(p: crate::UnityEngine::Pose) -> crate::GlobalNamespace::PoseSerializable = "op_Implicit";
            static fn op_Implicit_PoseSerializable0(p: crate::GlobalNamespace::PoseSerializable) -> crate::UnityEngine::Pose = "op_Implicit";
            static fn op_Subtraction(a: crate::GlobalNamespace::PoseSerializable, b: crate::GlobalNamespace::PoseSerializable) -> crate::GlobalNamespace::PoseSerializable;
        }
    }
}
