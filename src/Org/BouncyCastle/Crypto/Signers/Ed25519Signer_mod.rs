use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Signers+Ed25519Signer")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Signers", "Ed25519Signer", feature = "Org+BouncyCastle+Crypto+Signers+Ed25519Signer")]
    class Ed25519Signer: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ISigner,
        }
        fields {
            pub buffer: __il::Gc<crate::Org::BouncyCastle::Crypto::Signers::Ed25519Signer_Buffer>,
            pub forSigning: bool,
            pub privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Ed25519PrivateKeyParameters>,
            pub publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Ed25519PublicKeyParameters>,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Crypto+Signers+Ed25519Signer+Buffer")]
            pub Buffer = crate::Org::BouncyCastle::Crypto::Signers::Ed25519Signer_Buffer;
        }
        methods {
            virtual(14) fn BlockUpdate(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            virtual(15) fn GenerateSignature() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(12) fn Init(forSigning: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            virtual(17) fn Reset();
            virtual(13) fn Update(b: u8);
            virtual(16) fn VerifySignature(signature: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn _ctor() = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Signers+Ed25519Signer+Buffer")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Signers", "Ed25519Signer/Buffer", feature = "Org+BouncyCastle+Crypto+Signers+Ed25519Signer+Buffer")]
    class Ed25519Signer_Buffer: crate::System::IO::MemoryStream {
        methods {
            inst fn GenerateSignature(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Ed25519PrivateKeyParameters>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            inst fn Reset();
            inst fn VerifySignature(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Ed25519PublicKeyParameters>, signature: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
