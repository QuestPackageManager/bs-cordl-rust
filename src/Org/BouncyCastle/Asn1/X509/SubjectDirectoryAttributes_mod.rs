use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+SubjectDirectoryAttributes")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "SubjectDirectoryAttributes", feature = "Org+BouncyCastle+Asn1+X509+SubjectDirectoryAttributes")]
    class SubjectDirectoryAttributes: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub attributes: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectDirectoryAttributes>;
            ctor fn New_ArrayList1(attributes: __il::Gc<crate::System::Collections::ArrayList>);
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_IList2(attributes: __il::Gc<crate::System::Collections::IList>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_ArrayList1(attributes: __il::Gc<crate::System::Collections::ArrayList>) = ".ctor";
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_IList2(attributes: __il::Gc<crate::System::Collections::IList>) = ".ctor";
            inst fn get_Attributes() -> __il::Gc<crate::System::Collections::IEnumerable>;
        }
    }
}
