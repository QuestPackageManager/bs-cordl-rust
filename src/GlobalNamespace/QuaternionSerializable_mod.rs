use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_QuaternionSerializable")]
cordl_type! {
    #[il2cpp("", "QuaternionSerializable", feature = "QuaternionSerializable")]
    struct QuaternionSerializable {
        implements {
            crate::LiteNetLib::Utils::INetSerializable,
            crate::System::IEquatable_1<crate::GlobalNamespace::QuaternionSerializable>,
        }
        fields {
            pub _a: i32,
            pub _b: i32,
            pub _c: i32,
        }
        consts {
            kInvScale: f32 = 0.00008632201f32;
            kOneOverSqrtTwo: f32 = 0.70710677f32;
            kScale: f32 = 11584.53f32;
            kSqrtTwo: f32 = 1.4142135f32;
        }
        methods {
            inst fn Approximately(other: crate::GlobalNamespace::QuaternionSerializable) -> bool;
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_QuaternionSerializable0(other: crate::GlobalNamespace::QuaternionSerializable) -> bool = "Equals";
            static fn FromSmallest(sa: i32, sb: i32, sc: i32) -> crate::UnityEngine::Quaternion;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetSize() -> i32;
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            static fn ToSmallest(q: crate::UnityEngine::Quaternion, sa: __il::ByRefMut<i32>, sb: __il::ByRefMut<i32>, sc: __il::ByRefMut<i32>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_NetDataReader1(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) = ".ctor";
            inst fn _ctor_Quaternion0(q: crate::UnityEngine::Quaternion) = ".ctor";
            static fn get_identity() -> crate::GlobalNamespace::QuaternionSerializable;
            static fn op_Addition(a: crate::GlobalNamespace::QuaternionSerializable, b: crate::GlobalNamespace::QuaternionSerializable) -> crate::GlobalNamespace::QuaternionSerializable;
            static fn op_Implicit_Quaternion1(q: crate::UnityEngine::Quaternion) -> crate::GlobalNamespace::QuaternionSerializable = "op_Implicit";
            static fn op_Implicit_QuaternionSerializable0(q: crate::GlobalNamespace::QuaternionSerializable) -> crate::UnityEngine::Quaternion = "op_Implicit";
            static fn op_Subtraction(a: crate::GlobalNamespace::QuaternionSerializable, b: crate::GlobalNamespace::QuaternionSerializable) -> crate::GlobalNamespace::QuaternionSerializable;
        }
    }
}
