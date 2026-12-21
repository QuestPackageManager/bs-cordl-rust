use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SyncStateId")]
cordl_type! {
    #[il2cpp("", "SyncStateId", feature = "SyncStateId")]
    struct SyncStateId {
        implements {
            crate::LiteNetLib::Utils::INetImmutableSerializable,
            crate::LiteNetLib::Utils::INetImmutableSerializable_1<crate::GlobalNamespace::SyncStateId>,
            crate::System::IEquatable_1<crate::GlobalNamespace::SyncStateId>,
        }
        fields {
            pub _id: u8,
        }
        consts {
            kMaxValue: u8 = 128u8;
        }
        methods {
            inst fn Before(other: crate::GlobalNamespace::SyncStateId) -> bool;
            inst fn CreateFromSerializedData(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> crate::GlobalNamespace::SyncStateId;
            static fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> crate::GlobalNamespace::SyncStateId;
            static fn DeserializeWithFlag(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, flag: __il::ByRefMut<bool>) -> crate::GlobalNamespace::SyncStateId;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_SyncStateId0(other: crate::GlobalNamespace::SyncStateId) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn Increment() -> crate::GlobalNamespace::SyncStateId;
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn SerializeWithFlag(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, flag: bool);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(id: u8) = ".ctor";
            static fn op_Equality(a: crate::GlobalNamespace::SyncStateId, b: crate::GlobalNamespace::SyncStateId) -> bool;
            static fn op_Inequality(a: crate::GlobalNamespace::SyncStateId, b: crate::GlobalNamespace::SyncStateId) -> bool;
        }
    }
}
