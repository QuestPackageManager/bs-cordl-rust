use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+DesParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "DesParameters", feature = "Org+BouncyCastle+Crypto+Parameters+DesParameters")]
    class DesParameters: crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter {
        consts {
            DesKeyLength: i32 = 8i32;
            N_DES_WEAK_KEYS: i32 = 16i32;
        }
        methods {
            static fn IsWeakKey_Il2CppArray1(key: __il::Gc<__il::Il2CppArray<u8>>) -> bool = "IsWeakKey";
            static fn IsWeakKey_i32_0(key: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> bool = "IsWeakKey";
            ctor fn New_Il2CppArray0(key: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_i32_i32_1(key: __il::Gc<__il::Il2CppArray<u8>>, keyOff: i32, keyLen: i32);
            static fn SetOddParity_Il2CppArray1(bytes: __il::Gc<__il::Il2CppArray<u8>>) = "SetOddParity";
            static fn SetOddParity_Il2CppArray_i32_i32_2(bytes: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) = "SetOddParity";
            static fn SetOddParity_u8_0(b: u8) -> u8 = "SetOddParity";
            inst fn _ctor_Il2CppArray0(key: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_i32_i32_1(key: __il::Gc<__il::Il2CppArray<u8>>, keyOff: i32, keyLen: i32) = ".ctor";
        }
    }
}
