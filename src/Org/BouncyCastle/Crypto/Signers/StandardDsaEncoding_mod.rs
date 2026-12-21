use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Signers+StandardDsaEncoding")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Signers", "StandardDsaEncoding", feature = "Org+BouncyCastle+Crypto+Signers+StandardDsaEncoding")]
    class StandardDsaEncoding: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Signers::IDsaEncoding,
        }
        methods {
            virtual(8) fn CheckValue(n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(6) fn Decode(n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, encoding: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>;
            virtual(9) fn DecodeValue(n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, s: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>, pos: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(7) fn Encode(n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, r: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, s: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(10) fn EncodeValue(n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
