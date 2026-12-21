use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+ClassMap")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "ClassMap", feature = "System+Xml+Serialization+ClassMap")]
    class ClassMap: crate::System::Xml::Serialization::ObjectMap {
        fields {
            pub _elements: __il::Gc<crate::System::Collections::Hashtable>,
            pub _elementMembers: __il::Gc<crate::System::Collections::ArrayList>,
            pub _attributeMembers: __il::Gc<crate::System::Collections::Hashtable>,
            pub _attributeMembersArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Serialization::XmlTypeMapMemberAttribute>>>,
            pub _flatLists: __il::Gc<crate::System::Collections::ArrayList>,
            pub _allMembers: __il::Gc<crate::System::Collections::ArrayList>,
            pub _membersWithDefault: __il::Gc<crate::System::Collections::ArrayList>,
            pub _listMembers: __il::Gc<crate::System::Collections::ArrayList>,
            pub _defaultAnyElement: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMemberAnyElement>,
            pub _defaultAnyAttribute: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMemberAnyAttribute>,
            pub _namespaceDeclarations: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMemberNamespaces>,
            pub _xmlTextCollector: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMember>,
            pub _returnMember: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMember>,
            pub _ignoreMemberNamespace: bool,
            pub _canBeSimpleType: bool,
            pub _isOrderDependentMap: crate::System::Nullable_1<bool>,
        }
        methods {
            inst fn AddMember(member: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMember>);
            inst fn BuildKey(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, explicitOrder: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn GetAttribute(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMemberAttribute>;
            inst fn GetElement_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapElementInfo> = "GetElement";
            inst fn GetElement_i32_0(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, minimalOrder: i32) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapElementInfo> = "GetElement";
            ctor fn New();
            inst fn RegisterFlatList(member: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMemberExpandable>);
            inst fn SetCanBeSimpleType(can: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_AllMembers() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn get_AttributeMembers() -> __il::Gc<crate::System::Collections::ICollection>;
            inst fn get_DefaultAnyAttributeMember() -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMemberAnyAttribute>;
            inst fn get_DefaultAnyElementMember() -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMemberAnyElement>;
            inst fn get_ElementMembers() -> __il::Gc<crate::System::Collections::ICollection>;
            inst fn get_FlatLists() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn get_HasSimpleContent() -> bool;
            inst fn get_IsOrderDependentMap() -> bool;
            inst fn get_ListMembers() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn get_NamespaceDeclarations() -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMemberNamespaces>;
            inst fn get_ReturnMember() -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMember>;
            inst fn get_SimpleContentBaseType() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn get_XmlTextCollector() -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMember>;
        }
    }
}
