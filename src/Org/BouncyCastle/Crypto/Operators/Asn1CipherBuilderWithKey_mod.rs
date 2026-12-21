use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Operators+Asn1CipherBuilderWithKey")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Operators", "Asn1CipherBuilderWithKey", feature = "Org+BouncyCastle+Crypto+Operators+Asn1CipherBuilderWithKey")]
    class Asn1CipherBuilderWithKey: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherBuilder,
            crate::Org::BouncyCastle::Crypto::ICipherBuilderWithKey,
        }
        fields {
            pub encKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>,
            pub algorithmIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
        }
        methods {
            inst fn BuildCipher(stream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipher>;
            inst fn GetMaxOutputSize(inputLen: i32) -> i32;
            ctor fn New(encryptionOID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, keySize: i32, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            inst fn _ctor(encryptionOID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, keySize: i32, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            inst fn get_AlgorithmDetails() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Key() -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>;
        }
    }
}
