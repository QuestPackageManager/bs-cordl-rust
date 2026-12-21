use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+BitConverterLE")]
cordl_type! {
    #[il2cpp("Mono.Security", "BitConverterLE", feature = "Mono+Security+BitConverterLE")]
    class BitConverterLE: __il::Il2CppObject {
        methods {
            static fn GetBytes_f32_0(value: f32) -> __il::Gc<__il::Il2CppArray<u8>> = "GetBytes";
            static fn GetBytes_f64_1(value: f64) -> __il::Gc<__il::Il2CppArray<u8>> = "GetBytes";
            static fn GetUIntBytes(bytes: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetULongBytes(bytes: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn ToDouble(value: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32) -> f64;
            static fn ToSingle(value: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32) -> f32;
            static fn UIntFromBytes(dst: __il::Gc<__il::Il2CppObject>, src: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32);
            static fn ULongFromBytes(dst: __il::Gc<__il::Il2CppObject>, src: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32);
        }
    }
}
