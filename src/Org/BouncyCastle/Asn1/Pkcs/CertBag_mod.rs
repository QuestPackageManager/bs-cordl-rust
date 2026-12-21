use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Pkcs+CertBag")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Pkcs", "CertBag", feature = "Org+BouncyCastle+Asn1+Pkcs+CertBag")]
    class CertBag: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub certID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub certValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::CertBag>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier_Asn1Object1(certID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, certValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Asn1Object1(certID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, certValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) = ".ctor";
            virtual(6) fn get_CertID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            virtual(7) fn get_CertValue() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
        }
    }
}
