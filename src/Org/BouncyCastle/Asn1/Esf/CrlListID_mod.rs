use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Esf+CrlListID")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Esf", "CrlListID", feature = "Org+BouncyCastle+Asn1+Esf+CrlListID")]
    class CrlListID: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub crls: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            inst fn GetCrls() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Esf::CrlValidatedID>>>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::CrlListID>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_IEnumerable2(crls: __il::Gc<crate::System::Collections::IEnumerable>);
            ctor fn New_Il2CppArray1(crls: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Esf::CrlValidatedID>>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_IEnumerable2(crls: __il::Gc<crate::System::Collections::IEnumerable>) = ".ctor";
            inst fn _ctor_Il2CppArray1(crls: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Esf::CrlValidatedID>>>) = ".ctor";
        }
    }
}
