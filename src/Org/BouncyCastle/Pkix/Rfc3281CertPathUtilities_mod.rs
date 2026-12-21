use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkix+Rfc3281CertPathUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkix", "Rfc3281CertPathUtilities", feature = "Org+BouncyCastle+Pkix+Rfc3281CertPathUtilities")]
    class Rfc3281CertPathUtilities: __il::Il2CppObject {
        methods {
            static fn AdditionalChecks(attrCert: __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate>, pkixParams: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>);
            static fn CheckCrl(dp: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DistributionPoint>, attrCert: __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate>, paramsPKIX: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>, validDate: crate::System::DateTime, issuerCert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, certStatus: __il::Gc<crate::Org::BouncyCastle::Pkix::CertStatus>, reasonMask: __il::Gc<crate::Org::BouncyCastle::Pkix::ReasonsMask>, certPathCerts: __il::Gc<crate::System::Collections::IList>);
            static fn CheckCrls(attrCert: __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate>, paramsPKIX: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>, issuerCert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, validDate: crate::System::DateTime, certPathCerts: __il::Gc<crate::System::Collections::IList>);
            ctor fn New();
            static fn ProcessAttrCert1(attrCert: __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate>, pkixParams: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>) -> __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPath>;
            static fn ProcessAttrCert2(certPath: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPath>, pkixParams: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>) -> __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPathValidatorResult>;
            static fn ProcessAttrCert3(acIssuerCert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, pkixParams: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>);
            static fn ProcessAttrCert4(acIssuerCert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, pkixParams: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>);
            static fn ProcessAttrCert5(attrCert: __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate>, pkixParams: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>);
            static fn ProcessAttrCert7(attrCert: __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate>, certPath: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPath>, holderCertPath: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPath>, pkixParams: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>);
            inst fn _ctor() = ".ctor";
        }
    }
}
