use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Signers+Gost3410DigestSigner")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Signers", "Gost3410DigestSigner", feature = "Org+BouncyCastle+Crypto+Signers+Gost3410DigestSigner")]
    class Gost3410DigestSigner: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ISigner,
        }
        fields {
            pub digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub dsaSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::IDsa>,
            pub _cordl_size: i32,
            pub halfSize: i32,
            pub forSigning: bool,
        }
        methods {
            virtual(14) fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32);
            virtual(15) fn GenerateSignature() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(12) fn Init(forSigning: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New(signer: __il::Gc<crate::Org::BouncyCastle::Crypto::IDsa>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            virtual(17) fn Reset();
            virtual(13) fn Update(input: u8);
            virtual(16) fn VerifySignature(signature: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn _ctor(signer: __il::Gc<crate::Org::BouncyCastle::Crypto::IDsa>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
