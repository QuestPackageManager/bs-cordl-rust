use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Signers+SM2Signer")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Signers", "SM2Signer", feature = "Org+BouncyCastle+Crypto+Signers+SM2Signer")]
    class SM2Signer: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ISigner,
        }
        fields {
            pub kCalculator: __il::Gc<crate::Org::BouncyCastle::Crypto::Signers::IDsaKCalculator>,
            pub digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub encoding: __il::Gc<crate::Org::BouncyCastle::Crypto::Signers::IDsaEncoding>,
            pub ecParams: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>,
            pub pubPoint: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>,
            pub ecKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECKeyParameters>,
            pub z: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn AddFieldElement(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, v: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>);
            inst fn AddUserID(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, userID: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(14) fn BlockUpdate(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            virtual(18) fn CalculateE(n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, message: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(19) fn CreateBasePointMultiplier() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::ECMultiplier>;
            virtual(17) fn GenerateSignature() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetZ(userID: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(12) fn Init(forSigning: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New_0();
            ctor fn New_IDigest1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            ctor fn New_IDsaEncoding2(encoding: __il::Gc<crate::Org::BouncyCastle::Crypto::Signers::IDsaEncoding>);
            ctor fn New_IDsaEncoding_IDigest3(encoding: __il::Gc<crate::Org::BouncyCastle::Crypto::Signers::IDsaEncoding>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            virtual(16) fn Reset();
            virtual(13) fn Update(b: u8);
            inst fn VerifySignature_BigInteger_BigInteger1(r: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, s: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> bool = "VerifySignature";
            virtual(15) fn VerifySignature_Il2CppArray0(signature: __il::Gc<__il::Il2CppArray<u8>>) -> bool = "VerifySignature";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IDigest1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
            inst fn _ctor_IDsaEncoding2(encoding: __il::Gc<crate::Org::BouncyCastle::Crypto::Signers::IDsaEncoding>) = ".ctor";
            inst fn _ctor_IDsaEncoding_IDigest3(encoding: __il::Gc<crate::Org::BouncyCastle::Crypto::Signers::IDsaEncoding>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
