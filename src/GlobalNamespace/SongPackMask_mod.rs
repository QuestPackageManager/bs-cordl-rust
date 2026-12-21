use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SongPackMask")]
cordl_type! {
    #[il2cpp("", "SongPackMask", feature = "SongPackMask")]
    struct SongPackMask {
        implements {
            crate::LiteNetLib::Utils::INetImmutableSerializable,
            crate::LiteNetLib::Utils::INetImmutableSerializable_1<crate::GlobalNamespace::SongPackMask>,
            crate::System::IEquatable_1<crate::GlobalNamespace::SongPackMask>,
        }
        fields {
            pub _bloomFilter: crate::GlobalNamespace::BitMask256,
        }
        consts {
            kHashBits: i32 = 15i32;
            kHashCount: i32 = 2i32;
            kToStringPrefix: &'static str = "[SongPackMask ";
            kToStringSuffix: &'static str = "]";
        }
        methods {
            inst fn Contains(other: crate::GlobalNamespace::SongPackMask) -> bool;
            inst fn CreateFromSerializedData(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> crate::GlobalNamespace::SongPackMask;
            static fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> crate::GlobalNamespace::SongPackMask;
            inst fn DifferenceFrom(other: crate::GlobalNamespace::SongPackMask) -> i32;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_SongPackMask0(other: crate::GlobalNamespace::SongPackMask) -> bool = "Equals";
            static fn FromBytes(bytes: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> crate::GlobalNamespace::SongPackMask;
            virtual(2) fn GetHashCode() -> i32;
            static fn Parse(stringSerializedMask: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::SongPackMask;
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn ToBytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn ToShortString() -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryParse(stringSerializedMask: __il::Gc<__il::Il2CppString>, songPackMask: __il::ByRefMut<crate::GlobalNamespace::SongPackMask>) -> bool;
            inst fn _ctor_BitMask256_1(bloomFilter: crate::GlobalNamespace::BitMask256) = ".ctor";
            inst fn _ctor_IEnumerable_1_2(packs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn _ctor_Il2CppString0(packId: __il::Gc<__il::Il2CppString>) = ".ctor";
            static fn get_all() -> crate::GlobalNamespace::SongPackMask;
            static fn op_BitwiseAnd(a: crate::GlobalNamespace::SongPackMask, b: crate::GlobalNamespace::SongPackMask) -> crate::GlobalNamespace::SongPackMask;
            static fn op_BitwiseOr(a: crate::GlobalNamespace::SongPackMask, b: crate::GlobalNamespace::SongPackMask) -> crate::GlobalNamespace::SongPackMask;
            static fn op_Equality(a: crate::GlobalNamespace::SongPackMask, b: crate::GlobalNamespace::SongPackMask) -> bool;
            static fn op_Implicit(id: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::SongPackMask;
            static fn op_Inequality(a: crate::GlobalNamespace::SongPackMask, b: crate::GlobalNamespace::SongPackMask) -> bool;
        }
    }
}
