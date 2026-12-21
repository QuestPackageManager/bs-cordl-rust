use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+SCrypt")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "SCrypt", feature = "Org+BouncyCastle+Crypto+Generators+SCrypt")]
    class SCrypt: __il::Il2CppObject {
        methods {
            static fn BlockMix(B: __il::Gc<__il::Il2CppArray<u32>>, X1: __il::Gc<__il::Il2CppArray<u32>>, X2: __il::Gc<__il::Il2CppArray<u32>>, Y: __il::Gc<__il::Il2CppArray<u32>>, r: i32);
            static fn Clear(array: __il::Gc<crate::System::Array>);
            static fn ClearAll(arrays: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Array>>>);
            static fn Generate(P: __il::Gc<__il::Il2CppArray<u8>>, S: __il::Gc<__il::Il2CppArray<u8>>, N: i32, r: i32, p: i32, dkLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn IsPowerOf2(x: i32) -> bool;
            static fn MFcrypt(P: __il::Gc<__il::Il2CppArray<u8>>, S: __il::Gc<__il::Il2CppArray<u8>>, N: i32, r: i32, p: i32, dkLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            static fn SMix(B: __il::Gc<__il::Il2CppArray<u32>>, BOff: i32, N: i32, d: i32, r: i32);
            static fn SingleIterationPBKDF2(P: __il::Gc<__il::Il2CppArray<u8>>, S: __il::Gc<__il::Il2CppArray<u8>>, dkLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn Xor(a: __il::Gc<__il::Il2CppArray<u32>>, b: __il::Gc<__il::Il2CppArray<u32>>, bOff: i32, output: __il::Gc<__il::Il2CppArray<u32>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
