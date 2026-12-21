use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Ocsp+RespData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Ocsp", "RespData", feature = "Org+BouncyCastle+Ocsp+RespData")]
    class RespData: crate::Org::BouncyCastle::X509::X509ExtensionBase {
        fields {
            pub data: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponseData>,
        }
        methods {
            inst fn GetResponderId() -> __il::Gc<crate::Org::BouncyCastle::Ocsp::RespID>;
            inst fn GetResponses() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Ocsp::SingleResp>>>;
            virtual(8) fn GetX509Extensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            ctor fn New(data: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponseData>);
            inst fn _ctor(data: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponseData>) = ".ctor";
            inst fn get_ProducedAt() -> crate::System::DateTime;
            inst fn get_ResponseExtensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            inst fn get_Version() -> i32;
        }
    }
}
