use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Utilities+Pack")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Utilities", "Pack", feature = "Org+BouncyCastle+Crypto+Utilities+Pack")]
    class Pack: __il::Il2CppObject {
        methods {
            static fn BE_To_UInt16_Il2CppArray0(bs: __il::Gc<__il::Il2CppArray<u8>>) -> u16 = "BE_To_UInt16";
            static fn BE_To_UInt16_i32_1(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) -> u16 = "BE_To_UInt16";
            static fn BE_To_UInt32_Il2CppArray0(bs: __il::Gc<__il::Il2CppArray<u8>>) -> u32 = "BE_To_UInt32";
            static fn BE_To_UInt32_i32_1(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) -> u32 = "BE_To_UInt32";
            static fn BE_To_UInt32_i32_Il2CppArray2(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32, ns: __il::Gc<__il::Il2CppArray<u32>>) = "BE_To_UInt32";
            static fn BE_To_UInt32_i32_Il2CppArray_i32_i32_3(bs: __il::Gc<__il::Il2CppArray<u8>>, bsOff: i32, ns: __il::Gc<__il::Il2CppArray<u32>>, nsOff: i32, nsLen: i32) = "BE_To_UInt32";
            static fn BE_To_UInt64_Il2CppArray0(bs: __il::Gc<__il::Il2CppArray<u8>>) -> u64 = "BE_To_UInt64";
            static fn BE_To_UInt64_i32_1(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) -> u64 = "BE_To_UInt64";
            static fn BE_To_UInt64_i32_Il2CppArray2(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32, ns: __il::Gc<__il::Il2CppArray<u64>>) = "BE_To_UInt64";
            static fn BE_To_UInt64_i32_Il2CppArray_i32_i32_3(bs: __il::Gc<__il::Il2CppArray<u8>>, bsOff: i32, ns: __il::Gc<__il::Il2CppArray<u64>>, nsOff: i32, nsLen: i32) = "BE_To_UInt64";
            static fn LE_To_UInt16_Il2CppArray0(bs: __il::Gc<__il::Il2CppArray<u8>>) -> u16 = "LE_To_UInt16";
            static fn LE_To_UInt16_i32_1(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) -> u16 = "LE_To_UInt16";
            static fn LE_To_UInt32_Il2CppArray0(bs: __il::Gc<__il::Il2CppArray<u8>>) -> u32 = "LE_To_UInt32";
            static fn LE_To_UInt32_i32_1(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) -> u32 = "LE_To_UInt32";
            static fn LE_To_UInt32_i32_Il2CppArray2(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32, ns: __il::Gc<__il::Il2CppArray<u32>>) = "LE_To_UInt32";
            static fn LE_To_UInt32_i32_Il2CppArray_i32_i32_3(bs: __il::Gc<__il::Il2CppArray<u8>>, bOff: i32, ns: __il::Gc<__il::Il2CppArray<u32>>, nOff: i32, count: i32) = "LE_To_UInt32";
            static fn LE_To_UInt32_i32_i32_4(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32, count: i32) -> __il::Gc<__il::Il2CppArray<u32>> = "LE_To_UInt32";
            static fn LE_To_UInt64_Il2CppArray0(bs: __il::Gc<__il::Il2CppArray<u8>>) -> u64 = "LE_To_UInt64";
            static fn LE_To_UInt64_i32_1(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) -> u64 = "LE_To_UInt64";
            static fn LE_To_UInt64_i32_Il2CppArray2(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32, ns: __il::Gc<__il::Il2CppArray<u64>>) = "LE_To_UInt64";
            static fn LE_To_UInt64_i32_Il2CppArray_i32_i32_3(bs: __il::Gc<__il::Il2CppArray<u8>>, bsOff: i32, ns: __il::Gc<__il::Il2CppArray<u64>>, nsOff: i32, nsLen: i32) = "LE_To_UInt64";
            ctor fn New();
            static fn UInt16_To_BE_i32_1(n: u16, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) = "UInt16_To_BE";
            static fn UInt16_To_BE_u16_Il2CppArray0(n: u16, bs: __il::Gc<__il::Il2CppArray<u8>>) = "UInt16_To_BE";
            static fn UInt16_To_LE_i32_1(n: u16, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) = "UInt16_To_LE";
            static fn UInt16_To_LE_u16_Il2CppArray0(n: u16, bs: __il::Gc<__il::Il2CppArray<u8>>) = "UInt16_To_LE";
            static fn UInt32_To_BE_Il2CppArray3(ns: __il::Gc<__il::Il2CppArray<u32>>) -> __il::Gc<__il::Il2CppArray<u8>> = "UInt32_To_BE";
            static fn UInt32_To_BE_Il2CppArray_Il2CppArray_i32_4(ns: __il::Gc<__il::Il2CppArray<u32>>, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) = "UInt32_To_BE";
            static fn UInt32_To_BE_Il2CppArray_i32_i32_Il2CppArray_i32_5(ns: __il::Gc<__il::Il2CppArray<u32>>, nsOff: i32, nsLen: i32, bs: __il::Gc<__il::Il2CppArray<u8>>, bsOff: i32) = "UInt32_To_BE";
            static fn UInt32_To_BE_u32_0(n: u32) -> __il::Gc<__il::Il2CppArray<u8>> = "UInt32_To_BE";
            static fn UInt32_To_BE_u32_Il2CppArray1(n: u32, bs: __il::Gc<__il::Il2CppArray<u8>>) = "UInt32_To_BE";
            static fn UInt32_To_BE_u32_Il2CppArray_i32_2(n: u32, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) = "UInt32_To_BE";
            static fn UInt32_To_LE_Il2CppArray3(ns: __il::Gc<__il::Il2CppArray<u32>>) -> __il::Gc<__il::Il2CppArray<u8>> = "UInt32_To_LE";
            static fn UInt32_To_LE_Il2CppArray_Il2CppArray_i32_4(ns: __il::Gc<__il::Il2CppArray<u32>>, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) = "UInt32_To_LE";
            static fn UInt32_To_LE_u32_0(n: u32) -> __il::Gc<__il::Il2CppArray<u8>> = "UInt32_To_LE";
            static fn UInt32_To_LE_u32_Il2CppArray1(n: u32, bs: __il::Gc<__il::Il2CppArray<u8>>) = "UInt32_To_LE";
            static fn UInt32_To_LE_u32_Il2CppArray_i32_2(n: u32, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) = "UInt32_To_LE";
            static fn UInt64_To_BE_Il2CppArray3(ns: __il::Gc<__il::Il2CppArray<u64>>) -> __il::Gc<__il::Il2CppArray<u8>> = "UInt64_To_BE";
            static fn UInt64_To_BE_Il2CppArray_Il2CppArray_i32_4(ns: __il::Gc<__il::Il2CppArray<u64>>, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) = "UInt64_To_BE";
            static fn UInt64_To_BE_Il2CppArray_i32_i32_Il2CppArray_i32_5(ns: __il::Gc<__il::Il2CppArray<u64>>, nsOff: i32, nsLen: i32, bs: __il::Gc<__il::Il2CppArray<u8>>, bsOff: i32) = "UInt64_To_BE";
            static fn UInt64_To_BE_u64_0(n: u64) -> __il::Gc<__il::Il2CppArray<u8>> = "UInt64_To_BE";
            static fn UInt64_To_BE_u64_Il2CppArray1(n: u64, bs: __il::Gc<__il::Il2CppArray<u8>>) = "UInt64_To_BE";
            static fn UInt64_To_BE_u64_Il2CppArray_i32_2(n: u64, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) = "UInt64_To_BE";
            static fn UInt64_To_LE_Il2CppArray3(ns: __il::Gc<__il::Il2CppArray<u64>>) -> __il::Gc<__il::Il2CppArray<u8>> = "UInt64_To_LE";
            static fn UInt64_To_LE_Il2CppArray_Il2CppArray_i32_4(ns: __il::Gc<__il::Il2CppArray<u64>>, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) = "UInt64_To_LE";
            static fn UInt64_To_LE_Il2CppArray_i32_i32_Il2CppArray_i32_5(ns: __il::Gc<__il::Il2CppArray<u64>>, nsOff: i32, nsLen: i32, bs: __il::Gc<__il::Il2CppArray<u8>>, bsOff: i32) = "UInt64_To_LE";
            static fn UInt64_To_LE_u64_0(n: u64) -> __il::Gc<__il::Il2CppArray<u8>> = "UInt64_To_LE";
            static fn UInt64_To_LE_u64_Il2CppArray1(n: u64, bs: __il::Gc<__il::Il2CppArray<u8>>) = "UInt64_To_LE";
            static fn UInt64_To_LE_u64_Il2CppArray_i32_2(n: u64, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) = "UInt64_To_LE";
            inst fn _ctor() = ".ctor";
        }
    }
}
