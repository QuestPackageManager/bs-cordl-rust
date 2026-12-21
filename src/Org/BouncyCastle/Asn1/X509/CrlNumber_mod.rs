use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+CrlNumber")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "CrlNumber", feature = "Org+BouncyCastle+Asn1+X509+CrlNumber")]
    class CrlNumber: crate::Org::BouncyCastle::Asn1::DerInteger {
        methods {
            ctor fn New(number: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(number: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn get_Number() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
