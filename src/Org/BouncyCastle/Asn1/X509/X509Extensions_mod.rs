use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+X509Extensions")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "X509Extensions", feature = "Org+BouncyCastle+Asn1+X509+X509Extensions")]
    class X509Extensions: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub extensions: __il::Gc<crate::System::Collections::IDictionary>,
            pub ordering: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            inst fn Equivalent(other: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) -> bool;
            inst fn GetCriticalExtensionOids() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>>>;
            inst fn GetExtensionOids_0() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>>> = "GetExtensionOids";
            inst fn GetExtensionOids__cordl_bool1(isCritical: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>>> = "GetExtensionOids";
            inst fn GetExtensionParsedValue_DerObjectIdentifier1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable> = "GetExtensionParsedValue";
            static fn GetExtensionParsedValue_X509Extensions_DerObjectIdentifier0(extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>, oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable> = "GetExtensionParsedValue";
            inst fn GetExtension_DerObjectIdentifier1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extension> = "GetExtension";
            static fn GetExtension_X509Extensions_DerObjectIdentifier0(extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>, oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extension> = "GetExtension";
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions> = "GetInstance";
            inst fn GetNonCriticalExtensionOids() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>>>;
            ctor fn New_ArrayList_ArrayList6(oids: __il::Gc<crate::System::Collections::ArrayList>, values: __il::Gc<crate::System::Collections::ArrayList>);
            ctor fn New_ArrayList_Hashtable5(ordering: __il::Gc<crate::System::Collections::ArrayList>, extensions: __il::Gc<crate::System::Collections::Hashtable>);
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Hashtable4(extensions: __il::Gc<crate::System::Collections::Hashtable>);
            ctor fn New_IDictionary1(extensions: __il::Gc<crate::System::Collections::IDictionary>);
            ctor fn New_IList_IDictionary2(ordering: __il::Gc<crate::System::Collections::IList>, extensions: __il::Gc<crate::System::Collections::IDictionary>);
            ctor fn New_IList_IList3(oids: __il::Gc<crate::System::Collections::IList>, values: __il::Gc<crate::System::Collections::IList>);
            inst fn Oids() -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            static fn ToOidArray(oids: __il::Gc<crate::System::Collections::IList>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>>>;
            inst fn _ctor_ArrayList_ArrayList6(oids: __il::Gc<crate::System::Collections::ArrayList>, values: __il::Gc<crate::System::Collections::ArrayList>) = ".ctor";
            inst fn _ctor_ArrayList_Hashtable5(ordering: __il::Gc<crate::System::Collections::ArrayList>, extensions: __il::Gc<crate::System::Collections::Hashtable>) = ".ctor";
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Hashtable4(extensions: __il::Gc<crate::System::Collections::Hashtable>) = ".ctor";
            inst fn _ctor_IDictionary1(extensions: __il::Gc<crate::System::Collections::IDictionary>) = ".ctor";
            inst fn _ctor_IList_IDictionary2(ordering: __il::Gc<crate::System::Collections::IList>, extensions: __il::Gc<crate::System::Collections::IDictionary>) = ".ctor";
            inst fn _ctor_IList_IList3(oids: __il::Gc<crate::System::Collections::IList>, values: __il::Gc<crate::System::Collections::IList>) = ".ctor";
            inst fn get_ExtensionOids() -> __il::Gc<crate::System::Collections::IEnumerable>;
        }
    }
}
