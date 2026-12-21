use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+NameConstraints")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "NameConstraints", feature = "Org+BouncyCastle+Asn1+X509+NameConstraints")]
    class NameConstraints: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub permitted: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub excluded: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            inst fn CreateSequence(subtrees: __il::Gc<crate::System::Collections::IList>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerSequence>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::NameConstraints>;
            ctor fn New_ArrayList_ArrayList1(permitted: __il::Gc<crate::System::Collections::ArrayList>, excluded: __il::Gc<crate::System::Collections::ArrayList>);
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_IList_IList2(permitted: __il::Gc<crate::System::Collections::IList>, excluded: __il::Gc<crate::System::Collections::IList>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_ArrayList_ArrayList1(permitted: __il::Gc<crate::System::Collections::ArrayList>, excluded: __il::Gc<crate::System::Collections::ArrayList>) = ".ctor";
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_IList_IList2(permitted: __il::Gc<crate::System::Collections::IList>, excluded: __il::Gc<crate::System::Collections::IList>) = ".ctor";
            inst fn get_ExcludedSubtrees() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>;
            inst fn get_PermittedSubtrees() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>;
        }
    }
}
