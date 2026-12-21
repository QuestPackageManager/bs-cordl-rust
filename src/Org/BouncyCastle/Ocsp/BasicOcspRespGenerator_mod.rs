use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Ocsp+BasicOcspRespGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Ocsp", "BasicOcspRespGenerator", feature = "Org+BouncyCastle+Ocsp+BasicOcspRespGenerator")]
    class BasicOcspRespGenerator: __il::Il2CppObject {
        fields {
            pub list: __il::Gc<crate::System::Collections::IList>,
            pub responseExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>,
            pub responderID: __il::Gc<crate::Org::BouncyCastle::Ocsp::RespID>,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Ocsp+BasicOcspRespGenerator+ResponseObject")]
            pub ResponseObject = crate::Org::BouncyCastle::Ocsp::BasicOcspRespGenerator_ResponseObject;
        }
        methods {
            inst fn AddResponse_CertificateID_CertificateStatus0(certID: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateID>, certStatus: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateStatus>) = "AddResponse";
            inst fn AddResponse_DateTime_DateTime_X509Extensions3(certID: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateID>, certStatus: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateStatus>, thisUpdate: crate::System::DateTime, nextUpdate: crate::System::DateTime, singleExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) = "AddResponse";
            inst fn AddResponse_DateTime_X509Extensions2(certID: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateID>, certStatus: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateStatus>, nextUpdate: crate::System::DateTime, singleExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) = "AddResponse";
            inst fn AddResponse_X509Extensions1(certID: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateID>, certStatus: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateStatus>, singleExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) = "AddResponse";
            inst fn GenerateResponse(signatureCalculator: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>, chain: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>>>, producedAt: crate::System::DateTime) -> __il::Gc<crate::Org::BouncyCastle::Ocsp::BasicOcspResp>;
            inst fn Generate_ISignatureFactory_Il2CppArray_DateTime2(signatureCalculatorFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>, chain: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>>>, producedAt: crate::System::DateTime) -> __il::Gc<crate::Org::BouncyCastle::Ocsp::BasicOcspResp> = "Generate";
            inst fn Generate_Il2CppString_AsymmetricKeyParameter_Il2CppArray_DateTime0(signingAlgorithm: __il::Gc<__il::Il2CppString>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, chain: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>>>, thisUpdate: crate::System::DateTime) -> __il::Gc<crate::Org::BouncyCastle::Ocsp::BasicOcspResp> = "Generate";
            inst fn Generate_Il2CppString_AsymmetricKeyParameter_Il2CppArray_DateTime_SecureRandom1(signingAlgorithm: __il::Gc<__il::Il2CppString>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, chain: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>>>, producedAt: crate::System::DateTime, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Ocsp::BasicOcspResp> = "Generate";
            ctor fn New_AsymmetricKeyParameter1(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            ctor fn New_RespID0(responderID: __il::Gc<crate::Org::BouncyCastle::Ocsp::RespID>);
            inst fn SetResponseExtensions(responseExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>);
            inst fn _ctor_AsymmetricKeyParameter1(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = ".ctor";
            inst fn _ctor_RespID0(responderID: __il::Gc<crate::Org::BouncyCastle::Ocsp::RespID>) = ".ctor";
            inst fn get_SignatureAlgNames() -> __il::Gc<crate::System::Collections::IEnumerable>;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Ocsp+BasicOcspRespGenerator+ResponseObject")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Ocsp", "BasicOcspRespGenerator/ResponseObject", feature = "Org+BouncyCastle+Ocsp+BasicOcspRespGenerator+ResponseObject")]
    class BasicOcspRespGenerator_ResponseObject: __il::Il2CppObject {
        fields {
            pub certId: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateID>,
            pub certStatus: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::CertStatus>,
            pub thisUpdate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>,
            pub nextUpdate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>,
            pub extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>,
        }
        methods {
            ctor fn New_DateTime_DateTime_X509Extensions1(certId: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateID>, certStatus: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateStatus>, thisUpdate: crate::System::DateTime, nextUpdate: crate::System::DateTime, extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>);
            ctor fn New_DateTime_X509Extensions0(certId: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateID>, certStatus: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateStatus>, thisUpdate: crate::System::DateTime, extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>);
            ctor fn New_DerGeneralizedTime_DerGeneralizedTime_X509Extensions2(certId: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateID>, certStatus: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateStatus>, thisUpdate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>, nextUpdate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>, extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>);
            inst fn ToResponse() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::SingleResponse>;
            inst fn _ctor_DateTime_DateTime_X509Extensions1(certId: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateID>, certStatus: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateStatus>, thisUpdate: crate::System::DateTime, nextUpdate: crate::System::DateTime, extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) = ".ctor";
            inst fn _ctor_DateTime_X509Extensions0(certId: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateID>, certStatus: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateStatus>, thisUpdate: crate::System::DateTime, extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) = ".ctor";
            inst fn _ctor_DerGeneralizedTime_DerGeneralizedTime_X509Extensions2(certId: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateID>, certStatus: __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateStatus>, thisUpdate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>, nextUpdate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>, extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) = ".ctor";
        }
    }
}
