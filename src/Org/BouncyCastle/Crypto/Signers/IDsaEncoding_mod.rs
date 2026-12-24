use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Signers+IDsaEncoding")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Signers", "IDsaEncoding", feature = "Org+BouncyCastle+Crypto+Signers+IDsaEncoding")]
    interface IDsaEncoding, contract = IDsaEncoding_Methods {
        methods {
            virtual(0) fn Decode(n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, encoding: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>;
            virtual(1) fn Encode(n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, r: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, s: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
