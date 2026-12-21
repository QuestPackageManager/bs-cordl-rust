use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Ocsp+BasicOcspResp")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Ocsp", "BasicOcspResp", feature = "Org+BouncyCastle+Ocsp+BasicOcspResp")]
    class BasicOcspResp: crate::Org::BouncyCastle::X509::X509ExtensionBase {
        fields {
            pub resp: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::BasicOcspResponse>,
            pub data: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponseData>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn GetCertList() -> __il::Gc<crate::System::Collections::IList>;
            inst fn GetCertificates(_cordl_type: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>;
            inst fn GetCerts() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>>>;
            inst fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetResponseData() -> __il::Gc<crate::Org::BouncyCastle::Ocsp::RespData>;
            inst fn GetSignature() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetTbsResponseData() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(8) fn GetX509Extensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            ctor fn New(resp: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::BasicOcspResponse>);
            inst fn Verify(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> bool;
            inst fn _ctor(resp: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::BasicOcspResponse>) = ".ctor";
            inst fn get_ProducedAt() -> crate::System::DateTime;
            inst fn get_ResponderId() -> __il::Gc<crate::Org::BouncyCastle::Ocsp::RespID>;
            inst fn get_ResponseExtensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            inst fn get_Responses() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Ocsp::SingleResp>>>;
            inst fn get_SignatureAlgName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SignatureAlgOid() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Version() -> i32;
        }
    }
}
