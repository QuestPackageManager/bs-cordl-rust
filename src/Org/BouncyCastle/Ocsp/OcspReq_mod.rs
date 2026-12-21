use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Ocsp+OcspReq")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Ocsp", "OcspReq", feature = "Org+BouncyCastle+Ocsp+OcspReq")]
    class OcspReq: crate::Org::BouncyCastle::X509::X509ExtensionBase {
        fields {
            pub req: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::OcspRequest>,
        }
        methods {
            inst fn GetCertList() -> __il::Gc<crate::System::Collections::IList>;
            inst fn GetCertificates(_cordl_type: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>;
            inst fn GetCerts() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>>>;
            inst fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetRequestList() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Ocsp::Req>>>;
            inst fn GetSignature() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetTbsRequest() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(8) fn GetX509Extensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            ctor fn New_Asn1InputStream3(aIn: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1InputStream>);
            ctor fn New_Il2CppArray1(req: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_OcspRequest0(req: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::OcspRequest>);
            ctor fn New_Stream2(inStr: __il::Gc<crate::System::IO::Stream>);
            inst fn Verify(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> bool;
            inst fn _ctor_Asn1InputStream3(aIn: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1InputStream>) = ".ctor";
            inst fn _ctor_Il2CppArray1(req: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_OcspRequest0(req: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::OcspRequest>) = ".ctor";
            inst fn _ctor_Stream2(inStr: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn get_IsSigned() -> bool;
            inst fn get_RequestExtensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            inst fn get_RequestorName() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>;
            inst fn get_SignatureAlgOid() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Version() -> i32;
        }
    }
}
