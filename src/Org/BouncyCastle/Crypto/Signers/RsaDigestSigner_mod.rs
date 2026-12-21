use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Signers+RsaDigestSigner")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Signers", "RsaDigestSigner", feature = "Org+BouncyCastle+Crypto+Signers+RsaDigestSigner")]
    class RsaDigestSigner: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ISigner,
        }
        fields {
            pub rsaEngine: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>,
            pub algId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub forSigning: bool,
        }
        methods {
            virtual(14) fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32);
            inst fn DerEncode(hash: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(15) fn GenerateSignature() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(12) fn Init(forSigning: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New_IAsymmetricBlockCipher_IDigest_AlgorithmIdentifier5(rsaEngine: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, algId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>);
            ctor fn New_IDigest0(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            ctor fn New_IDigest_AlgorithmIdentifier2(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, algId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>);
            ctor fn New_IDigest_DerObjectIdentifier1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, digestOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            ctor fn New_IRsa_IDigest_AlgorithmIdentifier4(rsa: __il::Gc<crate::Org::BouncyCastle::Crypto::IRsa>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, algId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>);
            ctor fn New_IRsa_IDigest_DerObjectIdentifier3(rsa: __il::Gc<crate::Org::BouncyCastle::Crypto::IRsa>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, digestOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            virtual(17) fn Reset();
            virtual(13) fn Update(input: u8);
            virtual(16) fn VerifySignature(signature: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn _ctor_IAsymmetricBlockCipher_IDigest_AlgorithmIdentifier5(rsaEngine: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, algId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) = ".ctor";
            inst fn _ctor_IDigest0(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
            inst fn _ctor_IDigest_AlgorithmIdentifier2(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, algId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) = ".ctor";
            inst fn _ctor_IDigest_DerObjectIdentifier1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, digestOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn _ctor_IRsa_IDigest_AlgorithmIdentifier4(rsa: __il::Gc<crate::Org::BouncyCastle::Crypto::IRsa>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, algId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) = ".ctor";
            inst fn _ctor_IRsa_IDigest_DerObjectIdentifier3(rsa: __il::Gc<crate::Org::BouncyCastle::Crypto::IRsa>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, digestOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
