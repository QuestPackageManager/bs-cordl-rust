use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Signers+ECGost3410Signer")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Signers", "ECGost3410Signer", feature = "Org+BouncyCastle+Crypto+Signers+ECGost3410Signer")]
    class ECGost3410Signer: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDsa,
            crate::Org::BouncyCastle::Crypto::IDsaExt,
        }
        fields {
            pub key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECKeyParameters>,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
            pub forSigning: bool,
        }
        methods {
            virtual(14) fn CreateBasePointMultiplier() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::ECMultiplier>;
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
