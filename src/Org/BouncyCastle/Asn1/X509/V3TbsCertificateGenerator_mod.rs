use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+V3TbsCertificateGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "V3TbsCertificateGenerator", feature = "Org+BouncyCastle+Asn1+X509+V3TbsCertificateGenerator")]
    class V3TbsCertificateGenerator: __il::Il2CppObject {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerTaggedObject>,
            pub serialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub signature: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>,
            pub startDate: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>,
            pub endDate: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>,
            pub subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>,
            pub subjectPublicKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>,
            pub extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>,
            pub altNamePresentAndCritical: bool,
            pub issuerUniqueID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
            pub subjectUniqueID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
        }
        methods {
            inst fn GenerateTbsCertificate() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::TbsCertificateStructure>;
            ctor fn New();
            inst fn SetEndDate_DerUtcTime0(endDate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtcTime>) = "SetEndDate";
            inst fn SetEndDate_Time1(endDate: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>) = "SetEndDate";
            inst fn SetExtensions(extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>);
            inst fn SetIssuer(issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>);
            inst fn SetIssuerUniqueID(uniqueID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>);
            inst fn SetSerialNumber(serialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>);
            inst fn SetSignature(signature: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>);
            inst fn SetStartDate_DerUtcTime0(startDate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtcTime>) = "SetStartDate";
            inst fn SetStartDate_Time1(startDate: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>) = "SetStartDate";
            inst fn SetSubject(subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>);
            inst fn SetSubjectPublicKeyInfo(pubKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>);
            inst fn SetSubjectUniqueID(uniqueID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>);
            inst fn _ctor() = ".ctor";
        }
    }
}
