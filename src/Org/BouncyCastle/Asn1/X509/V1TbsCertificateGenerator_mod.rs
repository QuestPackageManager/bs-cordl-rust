use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+V1TbsCertificateGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "V1TbsCertificateGenerator", feature = "Org+BouncyCastle+Asn1+X509+V1TbsCertificateGenerator")]
    class V1TbsCertificateGenerator: __il::Il2CppObject {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerTaggedObject>,
            pub serialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub signature: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>,
            pub startDate: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>,
            pub endDate: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>,
            pub subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>,
            pub subjectPublicKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>,
        }
        methods {
            inst fn GenerateTbsCertificate() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::TbsCertificateStructure>;
            ctor fn New();
            inst fn SetEndDate_DerUtcTime1(endDate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtcTime>) = "SetEndDate";
            inst fn SetEndDate_Time0(endDate: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>) = "SetEndDate";
            inst fn SetIssuer(issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>);
            inst fn SetSerialNumber(serialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>);
            inst fn SetSignature(signature: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>);
            inst fn SetStartDate_DerUtcTime1(startDate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtcTime>) = "SetStartDate";
            inst fn SetStartDate_Time0(startDate: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>) = "SetStartDate";
            inst fn SetSubject(subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>);
            inst fn SetSubjectPublicKeyInfo(pubKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>);
            inst fn _ctor() = ".ctor";
        }
    }
}
