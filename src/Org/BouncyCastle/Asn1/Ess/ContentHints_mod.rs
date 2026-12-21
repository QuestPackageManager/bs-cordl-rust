use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ess+ContentHints")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ess", "ContentHints", feature = "Org+BouncyCastle+Asn1+Ess+ContentHints")]
    class ContentHints: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub contentDescription: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>,
            pub contentType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
        }
        methods {
            static fn GetInstance(o: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ess::ContentHints>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier1(contentType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            ctor fn New_DerObjectIdentifier_DerUtf8String2(contentType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, contentDescription: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier1(contentType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_DerUtf8String2(contentType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, contentDescription: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>) = ".ctor";
            inst fn get_ContentDescription() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>;
            inst fn get_ContentType() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
        }
    }
}
