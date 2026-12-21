use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Esf+OcspListID")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Esf", "OcspListID", feature = "Org+BouncyCastle+Asn1+Esf+OcspListID")]
    class OcspListID: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub ocspResponses: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OcspListID>;
            inst fn GetOcspResponses() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OcspResponsesID>>>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_IEnumerable2(ocspResponses: __il::Gc<crate::System::Collections::IEnumerable>);
            ctor fn New_Il2CppArray1(ocspResponses: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OcspResponsesID>>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_IEnumerable2(ocspResponses: __il::Gc<crate::System::Collections::IEnumerable>) = ".ctor";
            inst fn _ctor_Il2CppArray1(ocspResponses: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OcspResponsesID>>>) = ".ctor";
        }
    }
}
