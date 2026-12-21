use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlReflectionImporter")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlReflectionImporter", feature = "System+Xml+Serialization+XmlReflectionImporter")]
    class XmlReflectionImporter: __il::Il2CppObject {
        fields {
            pub initialDefaultNamespace: __il::Gc<__il::Il2CppString>,
            pub attributeOverrides: __il::Gc<crate::System::Xml::Serialization::XmlAttributeOverrides>,
            pub includedTypes: __il::Gc<crate::System::Collections::ArrayList>,
            pub helper: __il::Gc<crate::System::Xml::Serialization::ReflectionHelper>,
            pub arrayChoiceCount: i32,
            pub relatedMaps: __il::Gc<crate::System::Collections::ArrayList>,
            pub allowPrivateTypes: bool,
        }
        methods {
            inst fn CanBeNull(_cordl_type: __il::Gc<crate::System::Xml::Serialization::TypeData>) -> bool;
            inst fn CreateMapMember(declaringType: __il::Gc<crate::System::Type>, rmember: __il::Gc<crate::System::Xml::Serialization::XmlReflectionMember>, defaultNamespace: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMember>;
            inst fn CreateTypeMapping(typeData: __il::Gc<crate::System::Xml::Serialization::TypeData>, root: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>, defaultXmlType: __il::Gc<__il::Il2CppString>, defaultNamespace: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>;
            inst fn GetDefaultValue(typeData: __il::Gc<crate::System::Xml::Serialization::TypeData>, defaultValue: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetReflectionMembers(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Xml::Serialization::XmlReflectionMember>>>;
            inst fn GetTypeNamespace(typeData: __il::Gc<crate::System::Xml::Serialization::TypeData>, root: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>, defaultNamespace: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn ImportAnyElementInfo(defaultNamespace: __il::Gc<__il::Il2CppString>, rmember: __il::Gc<crate::System::Xml::Serialization::XmlReflectionMember>, member: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMemberElement>, atts: __il::Gc<crate::System::Xml::Serialization::XmlAttributes>) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapElementInfoList>;
            inst fn ImportClassMapping_Type0(_cordl_type: __il::Gc<crate::System::Type>, root: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>, defaultNamespace: __il::Gc<__il::Il2CppString>, isBaseType: bool) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping> = "ImportClassMapping";
            inst fn ImportClassMapping_TypeData1(typeData: __il::Gc<crate::System::Xml::Serialization::TypeData>, root: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>, defaultNamespace: __il::Gc<__il::Il2CppString>, isBaseType: bool) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping> = "ImportClassMapping";
            inst fn ImportElementInfo(cls: __il::Gc<crate::System::Type>, defaultName: __il::Gc<__il::Il2CppString>, defaultNamespace: __il::Gc<__il::Il2CppString>, defaultType: __il::Gc<crate::System::Type>, member: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMemberElement>, atts: __il::Gc<crate::System::Xml::Serialization::XmlAttributes>) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapElementInfoList>;
            inst fn ImportEnumMapping(typeData: __il::Gc<crate::System::Xml::Serialization::TypeData>, root: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>, defaultNamespace: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>;
            inst fn ImportIncludedTypes(_cordl_type: __il::Gc<crate::System::Type>, defaultNamespace: __il::Gc<__il::Il2CppString>);
            inst fn ImportListMapping_Type0(_cordl_type: __il::Gc<crate::System::Type>, root: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>, defaultNamespace: __il::Gc<__il::Il2CppString>, atts: __il::Gc<crate::System::Xml::Serialization::XmlAttributes>, nestingLevel: i32) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping> = "ImportListMapping";
            inst fn ImportListMapping_TypeData1(typeData: __il::Gc<crate::System::Xml::Serialization::TypeData>, root: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>, defaultNamespace: __il::Gc<__il::Il2CppString>, atts: __il::Gc<crate::System::Xml::Serialization::XmlAttributes>, nestingLevel: i32) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping> = "ImportListMapping";
            inst fn ImportPrimitiveMapping(typeData: __il::Gc<crate::System::Xml::Serialization::TypeData>, root: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>, defaultNamespace: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>;
            inst fn ImportTextElementInfo(list: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapElementInfoList>, defaultType: __il::Gc<crate::System::Type>, member: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMemberElement>, atts: __il::Gc<crate::System::Xml::Serialization::XmlAttributes>, defaultNamespace: __il::Gc<__il::Il2CppString>);
            inst fn ImportTypeMapping_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping> = "ImportTypeMapping";
            inst fn ImportTypeMapping_TypeData_XmlRootAttribute_Il2CppString3(typeData: __il::Gc<crate::System::Xml::Serialization::TypeData>, root: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>, defaultNamespace: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping> = "ImportTypeMapping";
            inst fn ImportTypeMapping_Type_Il2CppString1(_cordl_type: __il::Gc<crate::System::Type>, defaultNamespace: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping> = "ImportTypeMapping";
            inst fn ImportTypeMapping_Type_XmlRootAttribute_Il2CppString2(_cordl_type: __il::Gc<crate::System::Type>, root: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>, defaultNamespace: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping> = "ImportTypeMapping";
            inst fn ImportXmlNodeMapping(typeData: __il::Gc<crate::System::Xml::Serialization::TypeData>, root: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>, defaultNamespace: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>;
            inst fn ImportXmlSerializableMapping(typeData: __il::Gc<crate::System::Xml::Serialization::TypeData>, root: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>, defaultNamespace: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>;
            inst fn IncludeType(_cordl_type: __il::Gc<crate::System::Type>);
            ctor fn New(attributeOverrides: __il::Gc<crate::System::Xml::Serialization::XmlAttributeOverrides>, defaultNamespace: __il::Gc<__il::Il2CppString>);
            inst fn RegisterDerivedMap(map: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, derivedMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>);
            inst fn _ctor(attributeOverrides: __il::Gc<crate::System::Xml::Serialization::XmlAttributeOverrides>, defaultNamespace: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
