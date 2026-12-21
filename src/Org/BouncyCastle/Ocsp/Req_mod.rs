use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Ocsp+Req")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Ocsp", "Req", feature = "Org+BouncyCastle+Ocsp+Req")]
    class Req: crate::Org::BouncyCastle::X509::X509ExtensionBase {
        fields {
            pub req: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::Request>,
        }
        methods {
            inst fn GetCertID() -> __il::Gc<crate::Org::BouncyCastle::Ocsp::CertificateID>;
            virtual(8) fn GetX509Extensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            ctor fn New(req: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::Request>);
            inst fn _ctor(req: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::Request>) = ".ctor";
            inst fn get_SingleRequestExtensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
        }
    }
}
