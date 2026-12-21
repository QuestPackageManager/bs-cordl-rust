use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+CcmParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "CcmParameters", feature = "Org+BouncyCastle+Crypto+Parameters+CcmParameters")]
    class CcmParameters: crate::Org::BouncyCastle::Crypto::Parameters::AeadParameters {
        methods {
            ctor fn New(key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>, macSize: i32, nonce: __il::Gc<__il::Il2CppArray<u8>>, associatedText: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>, macSize: i32, nonce: __il::Gc<__il::Il2CppArray<u8>>, associatedText: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
