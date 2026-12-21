use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Numerics+BigIntegerCalculator")]
cordl_type! {
    #[il2cpp("System.Numerics", "BigIntegerCalculator", feature = "System+Numerics+BigIntegerCalculator")]
    class BigIntegerCalculator: __il::Il2CppObject {
        methods {
            static fn AddDivisor(left: __il::Gc<__il::Il2CppObject>, leftLength: i32, right: __il::Gc<__il::Il2CppObject>, rightLength: i32) -> u32;
            static fn AddSelf(left: __il::Gc<__il::Il2CppObject>, leftLength: i32, right: __il::Gc<__il::Il2CppObject>, rightLength: i32);
            static fn Add_Il2CppArray_Il2CppArray1(left: __il::Gc<__il::Il2CppArray<u32>>, right: __il::Gc<__il::Il2CppArray<u32>>) -> __il::Gc<__il::Il2CppArray<u32>> = "Add";
            static fn Add_Il2CppArray_u32_0(left: __il::Gc<__il::Il2CppArray<u32>>, right: u32) -> __il::Gc<__il::Il2CppArray<u32>> = "Add";
            static fn Add_Il2CppObject_i32_Il2CppObject_i32_Il2CppObject_i32_2(left: __il::Gc<__il::Il2CppObject>, leftLength: i32, right: __il::Gc<__il::Il2CppObject>, rightLength: i32, bits: __il::Gc<__il::Il2CppObject>, bitsLength: i32) = "Add";
            static fn Compare(left: __il::Gc<__il::Il2CppArray<u32>>, right: __il::Gc<__il::Il2CppArray<u32>>) -> i32;
            static fn CreateCopy(value: __il::Gc<__il::Il2CppArray<u32>>) -> __il::Gc<__il::Il2CppArray<u32>>;
            static fn DivideGuessTooBig(q: u64, valHi: u64, valLo: u32, divHi: u32, divLo: u32) -> bool;
            static fn Divide_Il2CppArray_Il2CppArray1(left: __il::Gc<__il::Il2CppArray<u32>>, right: __il::Gc<__il::Il2CppArray<u32>>) -> __il::Gc<__il::Il2CppArray<u32>> = "Divide";
            static fn Divide_Il2CppArray_u32_0(left: __il::Gc<__il::Il2CppArray<u32>>, right: u32) -> __il::Gc<__il::Il2CppArray<u32>> = "Divide";
            static fn Divide_Il2CppObject_i32_Il2CppObject_i32_Il2CppObject_i32_2(left: __il::Gc<__il::Il2CppObject>, leftLength: i32, right: __il::Gc<__il::Il2CppObject>, rightLength: i32, bits: __il::Gc<__il::Il2CppObject>, bitsLength: i32) = "Divide";
            static fn LeadingZeros(value: u32) -> i32;
            static fn Multiply_Il2CppArray_Il2CppArray1(left: __il::Gc<__il::Il2CppArray<u32>>, right: __il::Gc<__il::Il2CppArray<u32>>) -> __il::Gc<__il::Il2CppArray<u32>> = "Multiply";
            static fn Multiply_Il2CppArray_u32_0(left: __il::Gc<__il::Il2CppArray<u32>>, right: u32) -> __il::Gc<__il::Il2CppArray<u32>> = "Multiply";
            static fn Multiply_Il2CppObject_i32_Il2CppObject_i32_Il2CppObject_i32_2(left: __il::Gc<__il::Il2CppObject>, leftLength: i32, right: __il::Gc<__il::Il2CppObject>, rightLength: i32, bits: __il::Gc<__il::Il2CppObject>, bitsLength: i32) = "Multiply";
            static fn Remainder_Il2CppArray1(left: __il::Gc<__il::Il2CppArray<u32>>, right: __il::Gc<__il::Il2CppArray<u32>>) -> __il::Gc<__il::Il2CppArray<u32>> = "Remainder";
            static fn Remainder_u32_0(left: __il::Gc<__il::Il2CppArray<u32>>, right: u32) -> u32 = "Remainder";
            static fn Square_Il2CppArray0(value: __il::Gc<__il::Il2CppArray<u32>>) -> __il::Gc<__il::Il2CppArray<u32>> = "Square";
            static fn Square_Il2CppObject_i32_Il2CppObject_i32_1(value: __il::Gc<__il::Il2CppObject>, valueLength: i32, bits: __il::Gc<__il::Il2CppObject>, bitsLength: i32) = "Square";
            static fn SubtractCore(left: __il::Gc<__il::Il2CppObject>, leftLength: i32, right: __il::Gc<__il::Il2CppObject>, rightLength: i32, core: __il::Gc<__il::Il2CppObject>, coreLength: i32);
            static fn SubtractDivisor(left: __il::Gc<__il::Il2CppObject>, leftLength: i32, right: __il::Gc<__il::Il2CppObject>, rightLength: i32, q: u64) -> u32;
            static fn Subtract_Il2CppArray_Il2CppArray1(left: __il::Gc<__il::Il2CppArray<u32>>, right: __il::Gc<__il::Il2CppArray<u32>>) -> __il::Gc<__il::Il2CppArray<u32>> = "Subtract";
            static fn Subtract_Il2CppArray_u32_0(left: __il::Gc<__il::Il2CppArray<u32>>, right: u32) -> __il::Gc<__il::Il2CppArray<u32>> = "Subtract";
            static fn Subtract_Il2CppObject_i32_Il2CppObject_i32_Il2CppObject_i32_2(left: __il::Gc<__il::Il2CppObject>, leftLength: i32, right: __il::Gc<__il::Il2CppObject>, rightLength: i32, bits: __il::Gc<__il::Il2CppObject>, bitsLength: i32) = "Subtract";
        }
    }
}
