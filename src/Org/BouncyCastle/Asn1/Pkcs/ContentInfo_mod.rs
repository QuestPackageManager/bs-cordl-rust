use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Pkcs+ContentInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Pkcs", "ContentInfo", feature = "Org+BouncyCastle+Asn1+Pkcs+ContentInfo")]
    class ContentInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub contentType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub content: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::ContentInfo>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier_Asn1Encodable1(contentType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, content: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Asn1Encodable1(contentType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, content: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn get_Content() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
            inst fn get_ContentType() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
        }
    }
}
