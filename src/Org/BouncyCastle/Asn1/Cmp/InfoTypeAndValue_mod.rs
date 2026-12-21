use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+InfoTypeAndValue")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "InfoTypeAndValue", feature = "Org+BouncyCastle+Asn1+Cmp+InfoTypeAndValue")]
    class InfoTypeAndValue: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub infoType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub infoValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::InfoTypeAndValue>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier1(infoType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            ctor fn New_DerObjectIdentifier_Asn1Encodable2(infoType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, optionalValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier1(infoType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Asn1Encodable2(infoType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, optionalValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            virtual(6) fn get_InfoType() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            virtual(7) fn get_InfoValue() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
        }
    }
}
