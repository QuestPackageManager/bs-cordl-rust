use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+Bitwise")]
cordl_type! {
    #[il2cpp("Unity.Collections", "Bitwise", feature = "Unity+Collections+Bitwise")]
    struct Bitwise, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            static fn AlignDown_i32_0(value: i32, alignPow2: i32) -> i32 = "AlignDown";
            static fn AlignDown_i64_1(value: i64, alignPow2: i32) -> i64 = "AlignDown";
            static fn AlignUp_i32_0(value: i32, alignPow2: i32) -> i32 = "AlignUp";
            static fn AlignUp_i64_1(value: i64, alignPow2: i32) -> i64 = "AlignUp";
            static fn CountBits(ptr: __il::Gc<__il::Il2CppObject>, length: i32, pos: i32, numBits: i32) -> i32;
            static fn ExtractBits_u32_u32_0(input: u32, pos: i32, mask: u32) -> u32 = "ExtractBits";
            static fn ExtractBits_u64_u64_1(input: u64, pos: i32, mask: u64) -> u64 = "ExtractBits";
            static fn Find(ptr: __il::Gc<__il::Il2CppObject>, pos: i32, count: i32, numBits: i32) -> i32;
            static fn FindByte(ptr: __il::Gc<__il::Il2CppObject>, beginBit: i32, endBit: i32, numBits: i32) -> i32;
            static fn FindUint(ptr: __il::Gc<__il::Il2CppObject>, beginBit: i32, endBit: i32, numBits: i32) -> i32;
            static fn FindUlong(ptr: __il::Gc<__il::Il2CppObject>, beginBit: i32, endBit: i32, numBits: i32) -> i32;
            static fn FindUpto14bits(ptr: __il::Gc<__il::Il2CppObject>, beginBit: i32, endBit: i32, numBits: i32) -> i32;
            static fn FindUpto6bits(ptr: __il::Gc<__il::Il2CppObject>, beginBit: i32, endBit: i32, numBits: i32) -> i32;
            static fn FindUshort(ptr: __il::Gc<__il::Il2CppObject>, beginBit: i32, endBit: i32, numBits: i32) -> i32;
            static fn FindWithBeginEnd(ptr: __il::Gc<__il::Il2CppObject>, beginBit: i32, endBit: i32, numBits: i32) -> i32;
            static fn FromBool(value: bool) -> i32;
            static fn GetBits(ptr: __il::Gc<__il::Il2CppObject>, length: i32, pos: i32, numBits: i32) -> u64;
            static fn IsSet(ptr: __il::Gc<__il::Il2CppObject>, pos: i32) -> bool;
            static fn ReplaceBits_u32_u32_u32_0(input: u32, pos: i32, mask: u32, value: u32) -> u32 = "ReplaceBits";
            static fn ReplaceBits_u64_u64_u64_1(input: u64, pos: i32, mask: u64, value: u64) -> u64 = "ReplaceBits";
            static fn SetBits_u32_u32_0(input: u32, pos: i32, mask: u32, value: bool) -> u32 = "SetBits";
            static fn SetBits_u64_u64_1(input: u64, pos: i32, mask: u64, value: bool) -> u64 = "SetBits";
            static fn TestAll(ptr: __il::Gc<__il::Il2CppObject>, length: i32, pos: i32, numBits: i32) -> bool;
            static fn TestAny(ptr: __il::Gc<__il::Il2CppObject>, length: i32, pos: i32, numBits: i32) -> bool;
            static fn TestNone(ptr: __il::Gc<__il::Il2CppObject>, length: i32, pos: i32, numBits: i32) -> bool;
            static fn lzcnt_u16_1(value: u16) -> i32 = "lzcnt";
            static fn lzcnt_u8_0(value: u8) -> i32 = "lzcnt";
            static fn sar(val: u16, shift: i32) -> u16;
            static fn tzcnt_u16_1(value: u16) -> i32 = "tzcnt";
            static fn tzcnt_u8_0(value: u8) -> i32 = "tzcnt";
        }
    }
}
