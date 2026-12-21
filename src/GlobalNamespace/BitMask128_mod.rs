use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BitMask128")]
cordl_type! {
    #[il2cpp("", "BitMask128", feature = "BitMask128")]
    struct BitMask128 {
        implements {
            crate::GlobalNamespace::IBitMask_1<crate::GlobalNamespace::BitMask128>,
            crate::LiteNetLib::Utils::INetImmutableSerializable,
            crate::LiteNetLib::Utils::INetImmutableSerializable_1<crate::GlobalNamespace::BitMask128>,
            crate::System::IEquatable_1<crate::GlobalNamespace::BitMask128>,
        }
        fields {
            pub _d0: u64,
            pub _d1: u64,
        }
        methods {
            inst fn CreateFromSerializedData(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> crate::GlobalNamespace::BitMask128;
            static fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> crate::GlobalNamespace::BitMask128;
            inst fn Equals_BitMask128_0(other: crate::GlobalNamespace::BitMask128) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn GetBits(offset: i32, count: i32) -> u64;
            virtual(2) fn GetHashCode() -> i32;
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn SetBits(offset: i32, bits: u64) -> crate::GlobalNamespace::BitMask128;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_u64_0(d0: u64, d1: u64) = ".ctor";
            inst fn _ctor_u64_1(value: u64) = ".ctor";
            inst fn get_bitCount() -> i32;
            static fn get_maxValue() -> crate::GlobalNamespace::BitMask128;
            static fn op_BitwiseAnd(a: __il::ByRef<crate::GlobalNamespace::BitMask128>, b: __il::ByRef<crate::GlobalNamespace::BitMask128>) -> crate::GlobalNamespace::BitMask128;
            static fn op_BitwiseOr(a: __il::ByRef<crate::GlobalNamespace::BitMask128>, b: __il::ByRef<crate::GlobalNamespace::BitMask128>) -> crate::GlobalNamespace::BitMask128;
            static fn op_Equality(a: __il::ByRef<crate::GlobalNamespace::BitMask128>, b: __il::ByRef<crate::GlobalNamespace::BitMask128>) -> bool;
            static fn op_ExclusiveOr(a: __il::ByRef<crate::GlobalNamespace::BitMask128>, b: __il::ByRef<crate::GlobalNamespace::BitMask128>) -> crate::GlobalNamespace::BitMask128;
            static fn op_Implicit(value: u64) -> crate::GlobalNamespace::BitMask128;
            static fn op_Inequality(a: __il::ByRef<crate::GlobalNamespace::BitMask128>, b: __il::ByRef<crate::GlobalNamespace::BitMask128>) -> bool;
            static fn op_LeftShift(a: __il::ByRef<crate::GlobalNamespace::BitMask128>, bits: i32) -> crate::GlobalNamespace::BitMask128;
            static fn op_RightShift(a: __il::ByRef<crate::GlobalNamespace::BitMask128>, bits: i32) -> crate::GlobalNamespace::BitMask128;
        }
    }
}
