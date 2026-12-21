use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Signers+X931Signer")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Signers", "X931Signer", feature = "Org+BouncyCastle+Crypto+Signers+X931Signer")]
    class X931Signer: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ISigner,
        }
        fields {
            pub digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>,
            pub kParam: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters>,
            pub trailer: i32,
            pub keyBits: i32,
            pub block: __il::Gc<__il::Il2CppArray<u8>>,
        }
        consts {
            TRAILER_IMPLICIT: i32 = 188i32;
            TRAILER_RIPEMD128: i32 = 13004i32;
            TRAILER_RIPEMD160: i32 = 12748i32;
            TRAILER_SHA1: i32 = 13260i32;
            TRAILER_SHA224: i32 = 14540i32;
            TRAILER_SHA256: i32 = 13516i32;
            TRAILER_SHA384: i32 = 14028i32;
            TRAILER_SHA512: i32 = 13772i32;
            TRAILER_WHIRLPOOL: i32 = 14284i32;
        }
        methods {
            virtual(14) fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            inst fn ClearBlock(block: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn CreateSignatureBlock();
            virtual(16) fn GenerateSignature() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(12) fn Init(forSigning: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New_IAsymmetricBlockCipher_IDigest1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            ctor fn New__cordl_bool0(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, isImplicit: bool);
            virtual(15) fn Reset();
            virtual(13) fn Update(b: u8);
            virtual(17) fn VerifySignature(signature: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn _ctor_IAsymmetricBlockCipher_IDigest1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
            inst fn _ctor__cordl_bool0(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, isImplicit: bool) = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
