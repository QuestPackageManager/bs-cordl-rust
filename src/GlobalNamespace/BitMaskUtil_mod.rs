use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BitMaskUtil")]
cordl_type! {
    #[il2cpp("", "BitMaskUtil", feature = "BitMaskUtil")]
    class BitMaskUtil: __il::Il2CppObject {
        methods {
            static fn NumberOfSetBits_u32_1(i: u32) -> u32 = "NumberOfSetBits";
            static fn NumberOfSetBits_u64_0(i: u64) -> u32 = "NumberOfSetBits";
            static fn ShiftLeft(value: __il::ByRef<u64>, shift: __il::ByRef<i32>) -> u64;
            static fn ShiftRight(value: __il::ByRef<u64>, shift: __il::ByRef<i32>) -> u64;
        }
    }
}
