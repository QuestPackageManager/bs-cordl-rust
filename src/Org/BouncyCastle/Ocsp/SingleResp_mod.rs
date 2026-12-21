use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Ocsp+SingleResp")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Ocsp", "SingleResp", feature = "Org+BouncyCastle+Ocsp+SingleResp")]
    class SingleResp: crate::Org::BouncyCastle::X509::X509ExtensionBase {
        fields {
            pub resp: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::SingleResponse>,
        }
        methods {
            inst fn GetCertID() -> __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateID>;
            inst fn GetCertStatus() -> __il::Gc<__il::Il2CppObject>;
            virtual(8) fn GetX509Extensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            ctor fn New(resp: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::SingleResponse>);
            inst fn _ctor(resp: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::SingleResponse>) = ".ctor";
            inst fn get_NextUpdate() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>;
            inst fn get_SingleExtensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            inst fn get_ThisUpdate() -> crate::System::DateTime;
        }
    }
}
