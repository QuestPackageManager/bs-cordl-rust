use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VarIntExtensions")]
cordl_type! {
    #[il2cpp("", "VarIntExtensions", feature = "VarIntExtensions")]
    class VarIntExtensions: __il::Il2CppObject {
        methods {
            static fn GetSize_i32_0(val: i32) -> i32 = "GetSize";
            static fn GetSize_i64_2(val: i64) -> i32 = "GetSize";
            static fn GetSize_u32_1(val: u32) -> i32 = "GetSize";
            static fn GetSize_u64_3(val: u64) -> i32 = "GetSize";
            static fn GetVarInt(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> i32;
            static fn GetVarLong(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> i64;
            static fn GetVarUInt(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> u32;
            static fn GetVarULong(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> u64;
            static fn PutVarInt(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, val: i32);
            static fn PutVarLong(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, val: i64);
            static fn PutVarUInt(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, val: u32);
            static fn PutVarULong(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, val: u64);
            static fn TryGetVarUInt(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, value: __il::ByRefMut<u32>) -> bool;
            static fn TryGetVarULong(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, value: __il::ByRefMut<u64>) -> bool;
        }
    }
}
