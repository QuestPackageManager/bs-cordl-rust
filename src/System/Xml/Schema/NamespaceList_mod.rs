use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+NamespaceList")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "NamespaceList", feature = "System+Xml+Schema+NamespaceList")]
    class NamespaceList: __il::Il2CppObject {
        fields {
            pub _cordl_type: crate::System::Xml::Schema::NamespaceList_ListType,
            pub set: __il::Gc<crate::System::Collections::Hashtable>,
            pub targetNamespace: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "System+Xml+Schema+NamespaceList+ListType")]
            pub ListType = crate::System::Xml::Schema::NamespaceList_ListType;
        }
        methods {
            virtual(4) fn Allows_Il2CppString0(ns: __il::Gc<__il::Il2CppString>) -> bool = "Allows";
            inst fn Allows_XmlQualifiedName1(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> bool = "Allows";
            inst fn Clone() -> __il::Gc<crate::System::Xml::Schema::NamespaceList>;
            inst fn CompareSetToOther(other: __il::Gc<crate::System::Xml::Schema::NamespaceList>) -> __il::Gc<crate::System::Xml::Schema::NamespaceList>;
            static fn Intersection(o1: __il::Gc<crate::System::Xml::Schema::NamespaceList>, o2: __il::Gc<crate::System::Xml::Schema::NamespaceList>, v1Compat: bool) -> __il::Gc<crate::System::Xml::Schema::NamespaceList>;
            static fn IsSubset(sub: __il::Gc<crate::System::Xml::Schema::NamespaceList>, _cordl_super: __il::Gc<crate::System::Xml::Schema::NamespaceList>) -> bool;
            ctor fn New_0();
            ctor fn New_Il2CppString_Il2CppString1(namespaces: __il::Gc<__il::Il2CppString>, targetNamespace: __il::Gc<__il::Il2CppString>);
            inst fn RemoveNamespace(tns: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn Union(o1: __il::Gc<crate::System::Xml::Schema::NamespaceList>, o2: __il::Gc<crate::System::Xml::Schema::NamespaceList>, v1Compat: bool) -> __il::Gc<crate::System::Xml::Schema::NamespaceList>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString1(namespaces: __il::Gc<__il::Il2CppString>, targetNamespace: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Enumerate() -> __il::Gc<crate::System::Collections::ICollection>;
            inst fn get_Excluded() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Type() -> crate::System::Xml::Schema::NamespaceList_ListType;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+NamespaceList+ListType")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "NamespaceList/ListType")]
    enum NamespaceList_ListType: i32 {
        Any = 0i32,
        Other = 1i32,
        Set = 2i32,
    }
}
