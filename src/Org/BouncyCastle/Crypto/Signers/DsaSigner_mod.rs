use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Signers+DsaSigner")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Signers", "DsaSigner", feature = "Org+BouncyCastle+Crypto+Signers+DsaSigner")]
    class DsaSigner: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDsa,
            crate::Org::BouncyCastle::Crypto::IDsaExt,
        }
        fields {
            pub kCalculator: __il::Gc<crate::Org::BouncyCastle::Crypto::Signers::IDsaKCalculator>,
            pub key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaKeyParameters>,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
        }
        methods {
            virtual(14) fn CalculateE(n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, message: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(12) fn GenerateSignature(message: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>;
            virtual(10) fn Init(forSigning: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            virtual(15) fn InitSecureRandom(needed: bool, provided: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>;
            ctor fn New_0();
            ctor fn New_IDsaKCalculator1(kCalculator: __il::Gc<crate::Org::BouncyCastle::Crypto::Signers::IDsaKCalculator>);
            virtual(13) fn VerifySignature(message: __il::Gc<__il::Il2CppArray<u8>>, r: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, s: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IDsaKCalculator1(kCalculator: __il::Gc<crate::Org::BouncyCastle::Crypto::Signers::IDsaKCalculator>) = ".ctor";
            virtual(9) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn get_Order() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
