use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Signers+DsaDigestSigner")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Signers", "DsaDigestSigner", feature = "Org+BouncyCastle+Crypto+Signers+DsaDigestSigner")]
    class DsaDigestSigner: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ISigner,
        }
        fields {
            pub dsa: __il::Gc<crate::Org::BouncyCastle::Crypto::IDsa>,
            pub digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub encoding: __il::Gc<crate::Org::BouncyCastle::Crypto::Signers::IDsaEncoding>,
            pub forSigning: bool,
        }
        methods {
            virtual(14) fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32);
            virtual(15) fn GenerateSignature() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(18) fn GetOrder() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(12) fn Init(forSigning: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New_IDsa0(dsa: __il::Gc<crate::Org::BouncyCastle::Crypto::IDsa>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            ctor fn New_IDsaExt_IDsaEncoding1(dsa: __il::Gc<crate::Org::BouncyCastle::Crypto::IDsaExt>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, encoding: __il::Gc<crate::Org::BouncyCastle::Crypto::Signers::IDsaEncoding>);
            virtual(17) fn Reset();
            virtual(13) fn Update(input: u8);
            virtual(16) fn VerifySignature(signature: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn _ctor_IDsa0(dsa: __il::Gc<crate::Org::BouncyCastle::Crypto::IDsa>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
            inst fn _ctor_IDsaExt_IDsaEncoding1(dsa: __il::Gc<crate::Org::BouncyCastle::Crypto::IDsaExt>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, encoding: __il::Gc<crate::Org::BouncyCastle::Crypto::Signers::IDsaEncoding>) = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
