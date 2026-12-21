use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+AeadParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "AeadParameters", feature = "Org+BouncyCastle+Crypto+Parameters+AeadParameters")]
    class AeadParameters: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherParameters,
        }
        fields {
            pub associatedText: __il::Gc<__il::Il2CppArray<u8>>,
            pub nonce: __il::Gc<__il::Il2CppArray<u8>>,
            pub key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>,
            pub macSize: i32,
        }
        methods {
            virtual(6) fn GetAssociatedText() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(7) fn GetNonce() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Il2CppArray1(key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>, macSize: i32, nonce: __il::Gc<__il::Il2CppArray<u8>>, associatedText: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_KeyParameter_i32_Il2CppArray0(key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>, macSize: i32, nonce: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor_Il2CppArray1(key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>, macSize: i32, nonce: __il::Gc<__il::Il2CppArray<u8>>, associatedText: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_KeyParameter_i32_Il2CppArray0(key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>, macSize: i32, nonce: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            virtual(4) fn get_Key() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>;
            virtual(5) fn get_MacSize() -> i32;
        }
    }
}
