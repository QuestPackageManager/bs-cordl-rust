use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Esf+CrlOcspRef")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Esf", "CrlOcspRef", feature = "Org+BouncyCastle+Asn1+Esf+CrlOcspRef")]
    class CrlOcspRef: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub crlids: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::CrlListID>,
            pub ocspids: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OcspListID>,
            pub otherRev: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherRevRefs>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::CrlOcspRef>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_CrlListID_OcspListID_OtherRevRefs1(crlids: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::CrlListID>, ocspids: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OcspListID>, otherRev: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherRevRefs>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_CrlListID_OcspListID_OtherRevRefs1(crlids: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::CrlListID>, ocspids: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OcspListID>, otherRev: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherRevRefs>) = ".ctor";
            inst fn get_CrlIDs() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::CrlListID>;
            inst fn get_OcspIDs() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OcspListID>;
            inst fn get_OtherRev() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherRevRefs>;
        }
    }
}
