use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ocsp+OcspResponse")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ocsp", "OcspResponse", feature = "Org+BouncyCastle+Asn1+Ocsp+OcspResponse")]
    class OcspResponse: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub responseStatus: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::OcspResponseStatus>,
            pub responseBytes: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponseBytes>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::OcspResponse> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::OcspResponse> = "GetInstance";
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_OcspResponseStatus_ResponseBytes0(responseStatus: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::OcspResponseStatus>, responseBytes: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponseBytes>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_OcspResponseStatus_ResponseBytes0(responseStatus: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::OcspResponseStatus>, responseBytes: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponseBytes>) = ".ctor";
            inst fn get_ResponseBytes() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponseBytes>;
            inst fn get_ResponseStatus() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::OcspResponseStatus>;
        }
    }
}
