use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Operators+RsaOaepWrapper")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Operators", "RsaOaepWrapper", feature = "Org+BouncyCastle+Crypto+Operators+RsaOaepWrapper")]
    class RsaOaepWrapper: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IKeyUnwrapper,
            crate::Org::BouncyCastle::Crypto::IKeyWrapper,
        }
        fields {
            pub algId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub engine: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>,
        }
        methods {
            ctor fn New(forWrapping: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, digestOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            inst fn Unwrap(cipherText: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockResult>;
            inst fn Wrap(keyData: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockResult>;
            inst fn _ctor(forWrapping: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, digestOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn get_AlgorithmDetails() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
