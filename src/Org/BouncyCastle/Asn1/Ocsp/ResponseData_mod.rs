use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ocsp+ResponseData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ocsp", "ResponseData", feature = "Org+BouncyCastle+Asn1+Ocsp+ResponseData")]
    class ResponseData: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub versionPresent: bool,
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub responderID: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponderID>,
            pub producedAt: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>,
            pub responses: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub responseExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponseData> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponseData> = "GetInstance";
            ctor fn New_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerInteger_ResponderID_DerGeneralizedTime_Asn1Sequence_X509Extensions0(version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, responderID: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponderID>, producedAt: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>, responses: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>, responseExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>);
            ctor fn New_ResponderID_DerGeneralizedTime_Asn1Sequence_X509Extensions1(responderID: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponderID>, producedAt: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>, responses: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>, responseExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerInteger_ResponderID_DerGeneralizedTime_Asn1Sequence_X509Extensions0(version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, responderID: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponderID>, producedAt: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>, responses: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>, responseExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) = ".ctor";
            inst fn _ctor_ResponderID_DerGeneralizedTime_Asn1Sequence_X509Extensions1(responderID: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponderID>, producedAt: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>, responses: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>, responseExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) = ".ctor";
            inst fn get_ProducedAt() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>;
            inst fn get_ResponderID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponderID>;
            inst fn get_ResponseExtensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            inst fn get_Responses() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>;
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
