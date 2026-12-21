use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+AttributeX509")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "AttributeX509", feature = "Org+BouncyCastle+Asn1+X509+AttributeX509")]
    class AttributeX509: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub attrType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub attrValues: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
        }
        methods {
            inst fn GetAttributeValues() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>>>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeX509>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier_Asn1Set1(attrType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, attrValues: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Asn1Set1(attrType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, attrValues: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) = ".ctor";
            inst fn get_AttrType() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_AttrValues() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
        }
    }
}
