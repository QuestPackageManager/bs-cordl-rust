use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+V2TbsCertListGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "V2TbsCertListGenerator", feature = "Org+BouncyCastle+Asn1+X509+V2TbsCertListGenerator")]
    class V2TbsCertListGenerator: __il::Il2CppObject {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub signature: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>,
            pub thisUpdate: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>,
            pub nextUpdate: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>,
            pub extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>,
            pub crlEntries: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            inst fn AddCrlEntry_Asn1Sequence0(crlEntry: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = "AddCrlEntry";
            inst fn AddCrlEntry_DerInteger_DerUtcTime_i32_1(userCertificate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, revocationDate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtcTime>, reason: i32) = "AddCrlEntry";
            inst fn AddCrlEntry_DerInteger_Time_X509Extensions4(userCertificate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, revocationDate: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>, extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) = "AddCrlEntry";
            inst fn AddCrlEntry_DerInteger_Time_i32_2(userCertificate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, revocationDate: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>, reason: i32) = "AddCrlEntry";
            inst fn AddCrlEntry_DerInteger_Time_i32_DerGeneralizedTime3(userCertificate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, revocationDate: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>, reason: i32, invalidityDate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>) = "AddCrlEntry";
            inst fn GenerateTbsCertList() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::TbsCertificateList>;
            ctor fn New();
            inst fn SetExtensions(extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>);
            inst fn SetIssuer(issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>);
            inst fn SetNextUpdate_DerUtcTime0(nextUpdate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtcTime>) = "SetNextUpdate";
            inst fn SetNextUpdate_Time1(nextUpdate: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>) = "SetNextUpdate";
            inst fn SetSignature(signature: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>);
            inst fn SetThisUpdate_DerUtcTime0(thisUpdate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtcTime>) = "SetThisUpdate";
            inst fn SetThisUpdate_Time1(thisUpdate: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>) = "SetThisUpdate";
            inst fn _ctor() = ".ctor";
        }
    }
}
