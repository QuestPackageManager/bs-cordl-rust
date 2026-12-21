use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+IesWithCipherParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "IesWithCipherParameters", feature = "Org+BouncyCastle+Crypto+Parameters+IesWithCipherParameters")]
    class IesWithCipherParameters: crate::Org::BouncyCastle::Crypto::Parameters::IesParameters, fields_at = 0x24 {
        fields {
            pub cipherKeySize: i32,
        }
        methods {
            ctor fn New(derivation: __il::Gc<__il::Il2CppArray<u8>>, encoding: __il::Gc<__il::Il2CppArray<u8>>, macKeySize: i32, cipherKeySize: i32);
            inst fn _ctor(derivation: __il::Gc<__il::Il2CppArray<u8>>, encoding: __il::Gc<__il::Il2CppArray<u8>>, macKeySize: i32, cipherKeySize: i32) = ".ctor";
            inst fn get_CipherKeySize() -> i32;
        }
    }
}
