use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+X509Name")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "X509Name", feature = "Org+BouncyCastle+Asn1+X509+X509Name")]
    class X509Name: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub ordering: __il::Gc<crate::System::Collections::IList>,
            pub converter: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509NameEntryConverter>,
            pub values: __il::Gc<crate::System::Collections::IList>,
            pub added: __il::Gc<crate::System::Collections::IList>,
            pub seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            inst fn AppendValue(buf: __il::Gc<crate::System::Text::StringBuilder>, oidSymbols: __il::Gc<crate::System::Collections::IDictionary>, oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, val: __il::Gc<__il::Il2CppString>);
            inst fn DecodeOid(name: __il::Gc<__il::Il2CppString>, lookUp: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn Equivalent_X509Name1(other: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>) -> bool = "Equivalent";
            inst fn Equivalent__cordl_bool0(other: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, inOrder: bool) -> bool = "Equivalent";
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name> = "GetInstance";
            inst fn GetOidList() -> __il::Gc<crate::System::Collections::IList>;
            inst fn GetValueList_0() -> __il::Gc<crate::System::Collections::IList> = "GetValueList";
            inst fn GetValueList_DerObjectIdentifier1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::System::Collections::IList> = "GetValueList";
            ctor fn New_0();
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_IList_IDictionary2(ordering: __il::Gc<crate::System::Collections::IList>, attributes: __il::Gc<crate::System::Collections::IDictionary>);
            ctor fn New_IList_IDictionary_X509NameEntryConverter3(ordering: __il::Gc<crate::System::Collections::IList>, attributes: __il::Gc<crate::System::Collections::IDictionary>, converter: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509NameEntryConverter>);
            ctor fn New_IList_IList4(oids: __il::Gc<crate::System::Collections::IList>, values: __il::Gc<crate::System::Collections::IList>);
            ctor fn New_IList_IList_X509NameEntryConverter5(oids: __il::Gc<crate::System::Collections::IList>, values: __il::Gc<crate::System::Collections::IList>, converter: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509NameEntryConverter>);
            ctor fn New_Il2CppString6(dirName: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_X509NameEntryConverter7(dirName: __il::Gc<__il::Il2CppString>, converter: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509NameEntryConverter>);
            ctor fn New__cordl_bool_IDictionary_Il2CppString10(reverse: bool, lookUp: __il::Gc<crate::System::Collections::IDictionary>, dirName: __il::Gc<__il::Il2CppString>);
            ctor fn New__cordl_bool_IDictionary_Il2CppString_X509NameEntryConverter11(reverse: bool, lookUp: __il::Gc<crate::System::Collections::IDictionary>, dirName: __il::Gc<__il::Il2CppString>, converter: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509NameEntryConverter>);
            ctor fn New__cordl_bool_Il2CppString8(reverse: bool, dirName: __il::Gc<__il::Il2CppString>);
            ctor fn New__cordl_bool_Il2CppString_X509NameEntryConverter9(reverse: bool, dirName: __il::Gc<__il::Il2CppString>, converter: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509NameEntryConverter>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            virtual(3) fn ToString_1() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString__cordl_bool_IDictionary0(reverse: bool, oidSymbols: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_IList_IDictionary2(ordering: __il::Gc<crate::System::Collections::IList>, attributes: __il::Gc<crate::System::Collections::IDictionary>) = ".ctor";
            inst fn _ctor_IList_IDictionary_X509NameEntryConverter3(ordering: __il::Gc<crate::System::Collections::IList>, attributes: __il::Gc<crate::System::Collections::IDictionary>, converter: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509NameEntryConverter>) = ".ctor";
            inst fn _ctor_IList_IList4(oids: __il::Gc<crate::System::Collections::IList>, values: __il::Gc<crate::System::Collections::IList>) = ".ctor";
            inst fn _ctor_IList_IList_X509NameEntryConverter5(oids: __il::Gc<crate::System::Collections::IList>, values: __il::Gc<crate::System::Collections::IList>, converter: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509NameEntryConverter>) = ".ctor";
            inst fn _ctor_Il2CppString6(dirName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_X509NameEntryConverter7(dirName: __il::Gc<__il::Il2CppString>, converter: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509NameEntryConverter>) = ".ctor";
            inst fn _ctor__cordl_bool_IDictionary_Il2CppString10(reverse: bool, lookUp: __il::Gc<crate::System::Collections::IDictionary>, dirName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor__cordl_bool_IDictionary_Il2CppString_X509NameEntryConverter11(reverse: bool, lookUp: __il::Gc<crate::System::Collections::IDictionary>, dirName: __il::Gc<__il::Il2CppString>, converter: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509NameEntryConverter>) = ".ctor";
            inst fn _ctor__cordl_bool_Il2CppString8(reverse: bool, dirName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor__cordl_bool_Il2CppString_X509NameEntryConverter9(reverse: bool, dirName: __il::Gc<__il::Il2CppString>, converter: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509NameEntryConverter>) = ".ctor";
            static fn canonicalize(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn decodeObject(v: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            static fn equivalentStrings(s1: __il::Gc<__il::Il2CppString>, s2: __il::Gc<__il::Il2CppString>) -> bool;
            static fn get_DefaultReverse() -> bool;
            static fn set_DefaultReverse(value: bool);
            static fn stripInternalSpaces(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
