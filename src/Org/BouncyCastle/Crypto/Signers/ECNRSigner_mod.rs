use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Signers+ECNRSigner")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Signers", "ECNRSigner", feature = "Org+BouncyCastle+Crypto+Signers+ECNRSigner")]
    class ECNRSigner: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDsa,
            crate::Org::BouncyCastle::Crypto::IDsaExt,
        }
        fields {
            pub forSigning: bool,
            pub key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECKeyParameters>,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
        }
        methods {
            virtual(12) fn GenerateSignature(message: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>;
            virtual(10) fn Init(forSigning: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            virtual(13) fn VerifySignature(message: __il::Gc<__il::Il2CppArray<u8>>, r: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, s: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> bool;
            inst fn _ctor() = ".ctor";
            virtual(9) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn get_Order() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
