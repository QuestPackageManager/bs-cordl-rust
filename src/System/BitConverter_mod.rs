use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+BitConverter")]
cordl_type! {
    #[il2cpp("System", "BitConverter", feature = "System+BitConverter")]
    class BitConverter: __il::Il2CppObject {
        methods {
            static fn DoubleToInt64Bits(value: f64) -> i64;
            static fn GetBytes_Il2CppChar1(value: __il::Il2CppChar) -> __il::Gc<__il::Il2CppArray<u8>> = "GetBytes";
            static fn GetBytes__cordl_bool0(value: bool) -> __il::Gc<__il::Il2CppArray<u8>> = "GetBytes";
            static fn GetBytes_f32_8(value: f32) -> __il::Gc<__il::Il2CppArray<u8>> = "GetBytes";
            static fn GetBytes_f64_9(value: f64) -> __il::Gc<__il::Il2CppArray<u8>> = "GetBytes";
            static fn GetBytes_i16_2(value: i16) -> __il::Gc<__il::Il2CppArray<u8>> = "GetBytes";
            static fn GetBytes_i32_3(value: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "GetBytes";
            static fn GetBytes_i64_4(value: i64) -> __il::Gc<__il::Il2CppArray<u8>> = "GetBytes";
            static fn GetBytes_u16_5(value: u16) -> __il::Gc<__il::Il2CppArray<u8>> = "GetBytes";
            static fn GetBytes_u32_6(value: u32) -> __il::Gc<__il::Il2CppArray<u8>> = "GetBytes";
            static fn GetBytes_u64_7(value: u64) -> __il::Gc<__il::Il2CppArray<u8>> = "GetBytes";
            static fn Int32BitsToSingle(value: i32) -> f32;
            static fn Int64BitsToDouble(value: i64) -> f64;
            static fn SingleToInt32Bits(value: f32) -> i32;
            static fn ToChar(value: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32) -> __il::Il2CppChar;
            static fn ToDouble(value: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32) -> f64;
            static fn ToInt16(value: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32) -> i16;
            static fn ToInt32(value: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32) -> i32;
            static fn ToInt64(value: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32) -> i64;
            static fn ToSingle(value: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32) -> f32;
            static fn ToString_Il2CppArray1(value: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_i32_i32_0(value: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32, length: i32) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToUInt16(value: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32) -> u16;
            static fn ToUInt32(value: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32) -> u32;
            static fn ToUInt64(value: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32) -> u64;
            static fn TryWriteBytes(destination: crate::System::Span_1<u8>, value: u32) -> bool;
        }
    }
}
