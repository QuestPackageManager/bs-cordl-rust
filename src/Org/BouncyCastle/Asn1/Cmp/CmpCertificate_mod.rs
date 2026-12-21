use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+CmpCertificate")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "CmpCertificate", feature = "Org+BouncyCastle+Asn1+Cmp+CmpCertificate")]
    class CmpCertificate: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub x509v3PKCert: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>,
            pub x509v2AttrCert: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeCertificate>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CmpCertificate>;
            ctor fn New_AttributeCertificate0(x509v2AttrCert: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeCertificate>);
            ctor fn New_X509CertificateStructure1(x509v3PKCert: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_AttributeCertificate0(x509v2AttrCert: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeCertificate>) = ".ctor";
            inst fn _ctor_X509CertificateStructure1(x509v3PKCert: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>) = ".ctor";
            virtual(6) fn get_IsX509v3PKCert() -> bool;
            virtual(8) fn get_X509v2AttrCert() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeCertificate>;
            virtual(7) fn get_X509v3PKCert() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>;
        }
    }
}
