use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+V2AttributeCertificateInfoGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "V2AttributeCertificateInfoGenerator", feature = "Org+BouncyCastle+Asn1+X509+V2AttributeCertificateInfoGenerator")]
    class V2AttributeCertificateInfoGenerator: __il::Il2CppObject {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub holder: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Holder>,
            pub issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttCertIssuer>,
            pub signature: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub serialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>,
            pub issuerUniqueID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
            pub extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>,
            pub startDate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>,
            pub endDate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>,
        }
        methods {
            inst fn AddAttribute_AttributeX509_1(attribute: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeX509>) = "AddAttribute";
            inst fn AddAttribute_Il2CppString_Asn1Encodable0(oid: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = "AddAttribute";
            inst fn GenerateAttributeCertificateInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeCertificateInfo>;
            ctor fn New();
            inst fn SetEndDate(endDate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>);
            inst fn SetExtensions(extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>);
            inst fn SetHolder(holder: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Holder>);
            inst fn SetIssuer(issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttCertIssuer>);
            inst fn SetIssuerUniqueID(issuerUniqueID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>);
            inst fn SetSerialNumber(serialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>);
            inst fn SetSignature(signature: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>);
            inst fn SetStartDate(startDate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>);
            inst fn _ctor() = ".ctor";
        }
    }
}
