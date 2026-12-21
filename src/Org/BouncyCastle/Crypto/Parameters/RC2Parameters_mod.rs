use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+RC2Parameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "RC2Parameters", feature = "Org+BouncyCastle+Crypto+Parameters+RC2Parameters")]
    class RC2Parameters: crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter {
        fields {
            pub bits: i32,
        }
        methods {
            ctor fn New_Il2CppArray0(key: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_i32_2(key: __il::Gc<__il::Il2CppArray<u8>>, bits: i32);
            ctor fn New_i32_i32_1(key: __il::Gc<__il::Il2CppArray<u8>>, keyOff: i32, keyLen: i32);
            ctor fn New_i32_i32_i32_3(key: __il::Gc<__il::Il2CppArray<u8>>, keyOff: i32, keyLen: i32, bits: i32);
            inst fn _ctor_Il2CppArray0(key: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_i32_2(key: __il::Gc<__il::Il2CppArray<u8>>, bits: i32) = ".ctor";
            inst fn _ctor_i32_i32_1(key: __il::Gc<__il::Il2CppArray<u8>>, keyOff: i32, keyLen: i32) = ".ctor";
            inst fn _ctor_i32_i32_i32_3(key: __il::Gc<__il::Il2CppArray<u8>>, keyOff: i32, keyLen: i32, bits: i32) = ".ctor";
            inst fn get_EffectiveKeyBits() -> i32;
        }
    }
}
