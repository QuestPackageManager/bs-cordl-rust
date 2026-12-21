use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+ProtectedPart")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "ProtectedPart", feature = "Org+BouncyCastle+Asn1+Cmp+ProtectedPart")]
    class ProtectedPart: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub header: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeader>,
            pub body: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiBody>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::ProtectedPart>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_PkiHeader_PkiBody1(header: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeader>, body: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiBody>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_PkiHeader_PkiBody1(header: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeader>, body: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiBody>) = ".ctor";
            virtual(7) fn get_Body() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiBody>;
            virtual(6) fn get_Header() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeader>;
        }
    }
}
