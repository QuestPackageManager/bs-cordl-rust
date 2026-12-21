use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Ocsp+OcspReqGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Ocsp", "OcspReqGenerator", feature = "Org+BouncyCastle+Ocsp+OcspReqGenerator")]
    class OcspReqGenerator: __il::Il2CppObject {
        fields {
            pub list: __il::Gc<crate::System::Collections::IList>,
            pub requestorName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>,
            pub requestExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Ocsp+OcspReqGenerator+RequestObject")]
            pub RequestObject = crate::Org::BouncyCastle::Ocsp::OcspReqGenerator_RequestObject;
        }
        methods {
            inst fn AddRequest_CertificateID0(certId: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateID>) = "AddRequest";
            inst fn AddRequest_X509Extensions1(certId: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateID>, singleRequestExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) = "AddRequest";
            inst fn GenerateRequest(signingAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, chain: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>>>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Ocsp::OcspReq>;
            inst fn Generate_0() -> __il::Gc<crate::Org::BouncyCastle::Ocsp::OcspReq> = "Generate";
            inst fn Generate_Il2CppString_AsymmetricKeyParameter_Il2CppArray1(signingAlgorithm: __il::Gc<__il::Il2CppString>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, chain: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>>>) -> __il::Gc<crate::Org::BouncyCastle::Ocsp::OcspReq> = "Generate";
            inst fn Generate_Il2CppString_AsymmetricKeyParameter_Il2CppArray_SecureRandom2(signingAlgorithm: __il::Gc<__il::Il2CppString>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, chain: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>>>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Ocsp::OcspReq> = "Generate";
            ctor fn New();
            inst fn SetRequestExtensions(requestExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>);
            inst fn SetRequestorName_GeneralName1(requestorName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) = "SetRequestorName";
            inst fn SetRequestorName_X509Name0(requestorName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>) = "SetRequestorName";
            inst fn _ctor() = ".ctor";
            inst fn get_SignatureAlgNames() -> __il::Gc<crate::System::Collections::IEnumerable>;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Ocsp+OcspReqGenerator+RequestObject")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Ocsp", "OcspReqGenerator/RequestObject", feature = "Org+BouncyCastle+Ocsp+OcspReqGenerator+RequestObject")]
    class OcspReqGenerator_RequestObject: __il::Il2CppObject {
        fields {
            pub certId: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateID>,
            pub extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>,
        }
        methods {
            ctor fn New(certId: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateID>, extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>);
            inst fn ToRequest() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::Request>;
            inst fn _ctor(certId: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateID>, extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) = ".ctor";
        }
    }
}
