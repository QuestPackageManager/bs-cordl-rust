use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Esf+OtherRevRefs")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Esf", "OtherRevRefs", feature = "Org+BouncyCastle+Asn1+Esf+OtherRevRefs")]
    class OtherRevRefs: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub otherRevRefType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub otherRevRefs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherRevRefs>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier_Asn1Encodable1(otherRevRefType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, otherRevRefs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Asn1Encodable1(otherRevRefType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, otherRevRefs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn get_OtherRevRefType() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_OtherRevRefsObject() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
        }
    }
}
