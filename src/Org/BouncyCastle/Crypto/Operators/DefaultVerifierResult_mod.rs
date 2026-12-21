use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Operators+DefaultVerifierResult")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Operators", "DefaultVerifierResult", feature = "Org+BouncyCastle+Crypto+Operators+DefaultVerifierResult")]
    class DefaultVerifierResult: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IVerifier,
        }
        fields {
            pub mSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>,
        }
        methods {
            inst fn IsVerified_Il2CppArray0(signature: __il::Gc<__il::Il2CppArray<u8>>) -> bool = "IsVerified";
            inst fn IsVerified_i32_i32_1(sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32, sigLen: i32) -> bool = "IsVerified";
            ctor fn New(signer: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>);
            inst fn _ctor(signer: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>) = ".ctor";
        }
    }
}
