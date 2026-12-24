use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+HashAlgorithm")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "HashAlgorithm", feature = "Org+BouncyCastle+Crypto+Tls+HashAlgorithm")]
    class HashAlgorithm: __il::Il2CppObject, contract = HashAlgorithm_Methods {
        consts {
            md5: u8 = 1u8;
            none: u8 = 0u8;
            sha1: u8 = 2u8;
            sha224: u8 = 3u8;
            sha256: u8 = 4u8;
            sha384: u8 = 5u8;
            sha512: u8 = 6u8;
        }
        methods {
            static fn GetName(hashAlgorithm: u8) -> __il::Gc<__il::Il2CppString>;
            static fn GetText(hashAlgorithm: u8) -> __il::Gc<__il::Il2CppString>;
            static fn IsPrivate(hashAlgorithm: u8) -> bool;
            static fn IsRecognized(hashAlgorithm: u8) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
