use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ocsp+ResponseBytes")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ocsp", "ResponseBytes", feature = "Org+BouncyCastle+Asn1+Ocsp+ResponseBytes")]
    class ResponseBytes: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub responseType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub response: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponseBytes> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponseBytes> = "GetInstance";
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier_Asn1OctetString0(responseType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, response: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Asn1OctetString0(responseType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, response: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn get_Response() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            inst fn get_ResponseType() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
        }
    }
}
