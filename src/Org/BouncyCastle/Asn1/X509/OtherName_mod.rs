use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+OtherName")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "OtherName", feature = "Org+BouncyCastle+Asn1+X509+OtherName")]
    class OtherName: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub typeID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::OtherName>;
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier_Asn1Encodable0(typeID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Asn1Encodable0(typeID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            virtual(6) fn get_TypeID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_Value() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
        }
    }
}
