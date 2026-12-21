use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Signers+Ed25519phSigner")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Signers", "Ed25519phSigner", feature = "Org+BouncyCastle+Crypto+Signers+Ed25519phSigner")]
    class Ed25519phSigner: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ISigner,
        }
        fields {
            pub prehash: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub context: __il::Gc<__il::Il2CppArray<u8>>,
            pub forSigning: bool,
            pub privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Ed25519PrivateKeyParameters>,
            pub publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Ed25519PublicKeyParameters>,
        }
        methods {
            virtual(14) fn BlockUpdate(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            virtual(15) fn GenerateSignature() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(12) fn Init(forSigning: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New(context: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Reset();
            virtual(13) fn Update(b: u8);
            virtual(16) fn VerifySignature(signature: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn _ctor(context: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
