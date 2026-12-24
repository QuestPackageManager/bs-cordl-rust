use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Modes+Gcm+GcmUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Modes.Gcm", "GcmUtilities", feature = "Org+BouncyCastle+Crypto+Modes+Gcm+GcmUtilities")]
    class GcmUtilities: __il::Il2CppObject, contract = GcmUtilities_Methods {
        consts {
            E1: u32 = 3774873600u32;
            E1L: u64 = 16212958658533785600u64;
        }
        methods {
            static fn AsBytes_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<u32>>) -> __il::Gc<__il::Il2CppArray<u8>> = "AsBytes";
            static fn AsBytes_Il2CppArray1(x: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u8>>) = "AsBytes";
            static fn AsBytes_Il2CppArray2(x: __il::Gc<__il::Il2CppArray<u64>>) -> __il::Gc<__il::Il2CppArray<u8>> = "AsBytes";
            static fn AsBytes_Il2CppArray3(x: __il::Gc<__il::Il2CppArray<u64>>, z: __il::Gc<__il::Il2CppArray<u8>>) = "AsBytes";
            static fn AsUints_Il2CppArray0(bs: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u32>> = "AsUints";
            static fn AsUints_Il2CppArray1(bs: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u32>>) = "AsUints";
            static fn AsUlongs_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u64>> = "AsUlongs";
            static fn AsUlongs_Il2CppArray1(x: __il::Gc<__il::Il2CppArray<u8>>, z: __il::Gc<__il::Il2CppArray<u64>>) = "AsUlongs";
            static fn GenerateLookup() -> __il::Gc<__il::Il2CppArray<u32>>;
            static fn MultiplyP8_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<u32>>) = "MultiplyP8";
            static fn MultiplyP8_Il2CppArray1(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>) = "MultiplyP8";
            static fn MultiplyP_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<u32>>) = "MultiplyP";
            static fn MultiplyP_Il2CppArray1(x: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>) = "MultiplyP";
            static fn Multiply_Il2CppArray_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<u8>>, y: __il::Gc<__il::Il2CppArray<u8>>) = "Multiply";
            static fn Multiply_Il2CppArray_Il2CppArray1(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>) = "Multiply";
            static fn Multiply_Il2CppArray_Il2CppArray2(x: __il::Gc<__il::Il2CppArray<u64>>, y: __il::Gc<__il::Il2CppArray<u64>>) = "Multiply";
            ctor fn New();
            static fn OneAsBytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn OneAsUints() -> __il::Gc<__il::Il2CppArray<u32>>;
            static fn OneAsUlongs() -> __il::Gc<__il::Il2CppArray<u64>>;
            static fn ShiftRightN_Il2CppArray1(x: __il::Gc<__il::Il2CppArray<u32>>, n: i32, z: __il::Gc<__il::Il2CppArray<u32>>) -> u32 = "ShiftRightN";
            static fn ShiftRightN_Il2CppArray_i32_0(x: __il::Gc<__il::Il2CppArray<u32>>, n: i32) -> u32 = "ShiftRightN";
            static fn ShiftRight_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<u32>>) -> u32 = "ShiftRight";
            static fn ShiftRight_Il2CppArray1(x: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>) -> u32 = "ShiftRight";
            static fn Xor_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<u8>>, y: __il::Gc<__il::Il2CppArray<u8>>) = "Xor";
            static fn Xor_Il2CppArray6(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>) = "Xor";
            static fn Xor_Il2CppArray8(x: __il::Gc<__il::Il2CppArray<u64>>, y: __il::Gc<__il::Il2CppArray<u64>>) = "Xor";
            static fn Xor_Il2CppArray_Il2CppArray5(x: __il::Gc<__il::Il2CppArray<u8>>, y: __il::Gc<__il::Il2CppArray<u8>>, z: __il::Gc<__il::Il2CppArray<u8>>) = "Xor";
            static fn Xor_Il2CppArray_Il2CppArray7(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>) = "Xor";
            static fn Xor_Il2CppArray_Il2CppArray9(x: __il::Gc<__il::Il2CppArray<u64>>, y: __il::Gc<__il::Il2CppArray<u64>>, z: __il::Gc<__il::Il2CppArray<u64>>) = "Xor";
            static fn Xor_Il2CppArray_i32_1(x: __il::Gc<__il::Il2CppArray<u8>>, y: __il::Gc<__il::Il2CppArray<u8>>, yOff: i32) = "Xor";
            static fn Xor_Il2CppArray_i32_i32_3(x: __il::Gc<__il::Il2CppArray<u8>>, y: __il::Gc<__il::Il2CppArray<u8>>, yOff: i32, yLen: i32) = "Xor";
            static fn Xor_i32_Il2CppArray_i32_Il2CppArray_i32_2(x: __il::Gc<__il::Il2CppArray<u8>>, xOff: i32, y: __il::Gc<__il::Il2CppArray<u8>>, yOff: i32, z: __il::Gc<__il::Il2CppArray<u8>>, zOff: i32) = "Xor";
            static fn Xor_i32_Il2CppArray_i32_i32_4(x: __il::Gc<__il::Il2CppArray<u8>>, xOff: i32, y: __il::Gc<__il::Il2CppArray<u8>>, yOff: i32, len: i32) = "Xor";
            inst fn _ctor() = ".ctor";
        }
    }
}
