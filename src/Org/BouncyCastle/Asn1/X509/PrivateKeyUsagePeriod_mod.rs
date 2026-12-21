use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+PrivateKeyUsagePeriod")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "PrivateKeyUsagePeriod", feature = "Org+BouncyCastle+Asn1+X509+PrivateKeyUsagePeriod")]
    class PrivateKeyUsagePeriod: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub _notBefore: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>,
            pub _notAfter: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::PrivateKeyUsagePeriod>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_NotAfter() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>;
            inst fn get_NotBefore() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>;
        }
    }
}
