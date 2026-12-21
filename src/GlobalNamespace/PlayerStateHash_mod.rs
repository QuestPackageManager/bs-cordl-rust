use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerStateHash")]
cordl_type! {
    #[il2cpp("", "PlayerStateHash", feature = "PlayerStateHash")]
    struct PlayerStateHash {
        implements {
            crate::LiteNetLib::Utils::INetImmutableSerializable,
            crate::LiteNetLib::Utils::INetImmutableSerializable_1<crate::GlobalNamespace::PlayerStateHash>,
            crate::System::IEquatable_1<crate::GlobalNamespace::PlayerStateHash>,
        }
        fields {
            pub _bloomFilter: crate::GlobalNamespace::BitMask128,
        }
        consts {
            kToStringPrefix: &'static str = "[PlayerStateMask ";
            kToStringSuffix: &'static str = "]";
        }
        methods {
            inst fn AddState(state: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::PlayerStateHash;
            inst fn Contains(state: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn CreateFromSerializedData(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> crate::GlobalNamespace::PlayerStateHash;
            static fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> crate::GlobalNamespace::PlayerStateHash;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_PlayerStateHash0(other: crate::GlobalNamespace::PlayerStateHash) -> bool = "Equals";
            static fn FromBytes(bytes: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> crate::GlobalNamespace::PlayerStateHash;
            virtual(2) fn GetHashCode() -> i32;
            static fn Parse(stringSerializedMask: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::PlayerStateHash;
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn ToBytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn ToShortString() -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryParse(stringSerializedMask: __il::Gc<__il::Il2CppString>, playerStateHash: __il::ByRefMut<crate::GlobalNamespace::PlayerStateHash>) -> bool;
            inst fn _ctor_BitMask128_0(bloomFilter: crate::GlobalNamespace::BitMask128) = ".ctor";
            inst fn _ctor_HashSet_1_2(stateHashSet: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn _ctor_Il2CppString1(state: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
