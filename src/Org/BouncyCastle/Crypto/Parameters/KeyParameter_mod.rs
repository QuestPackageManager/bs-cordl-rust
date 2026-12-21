use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+KeyParameter")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "KeyParameter", feature = "Org+BouncyCastle+Crypto+Parameters+KeyParameter")]
    class KeyParameter: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherParameters,
        }
        fields {
            pub key: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn GetKey() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Il2CppArray0(key: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_i32_i32_1(key: __il::Gc<__il::Il2CppArray<u8>>, keyOff: i32, keyLen: i32);
            inst fn _ctor_Il2CppArray0(key: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_i32_i32_1(key: __il::Gc<__il::Il2CppArray<u8>>, keyOff: i32, keyLen: i32) = ".ctor";
        }
    }
}
