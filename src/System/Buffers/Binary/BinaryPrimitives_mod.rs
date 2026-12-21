use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Buffers+Binary+BinaryPrimitives")]
cordl_type! {
    #[il2cpp("System.Buffers.Binary", "BinaryPrimitives", feature = "System+Buffers+Binary+BinaryPrimitives")]
    class BinaryPrimitives: __il::Il2CppObject {
        methods {
            static fn ReverseEndianness_i32_0(value: i32) -> i32 = "ReverseEndianness";
            static fn ReverseEndianness_u16_1(value: u16) -> u16 = "ReverseEndianness";
            static fn ReverseEndianness_u32_2(value: u32) -> u32 = "ReverseEndianness";
        }
    }
}
