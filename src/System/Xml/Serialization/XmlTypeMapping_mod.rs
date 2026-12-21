use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlTypeMapping")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlTypeMapping", feature = "System+Xml+Serialization+XmlTypeMapping")]
    class XmlTypeMapping: crate::System::Xml::Serialization::XmlMapping {
        fields {
            pub xmlType: __il::Gc<__il::Il2CppString>,
            pub xmlTypeNamespace: __il::Gc<__il::Il2CppString>,
            pub _cordl_type: __il::Gc<crate::System::Xml::Serialization::TypeData>,
            pub baseMap: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>,
            pub multiReferenceType: bool,
            pub includeInSchema: bool,
            pub isNullable: bool,
            pub isAny: bool,
            pub _derivedTypes: __il::Gc<crate::System::Collections::ArrayList>,
        }
        methods {
            inst fn GetRealElementMap(name: __il::Gc<__il::Il2CppString>, ens: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>;
            inst fn GetRealTypeMap(objectType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>;
            ctor fn New(elementName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, typeData: __il::Gc<crate::System::Xml::Serialization::TypeData>, xmlType: __il::Gc<__il::Il2CppString>, xmlTypeNamespace: __il::Gc<__il::Il2CppString>);
            inst fn UpdateRoot(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn _ctor(elementName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, typeData: __il::Gc<crate::System::Xml::Serialization::TypeData>, xmlType: __il::Gc<__il::Il2CppString>, xmlTypeNamespace: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_BaseMap() -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>;
            inst fn get_DerivedTypes() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn get_HasXmlTypeNamespace() -> bool;
            inst fn get_IsAny() -> bool;
            inst fn get_IsNullable() -> bool;
            inst fn get_MultiReferenceType() -> bool;
            inst fn get_TypeData() -> __il::Gc<crate::System::Xml::Serialization::TypeData>;
            inst fn get_TypeFullName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_XmlType() -> __il::Gc<__il::Il2CppString>;
            inst fn get_XmlTypeNamespace() -> __il::Gc<__il::Il2CppString>;
            inst fn set_BaseMap(value: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>);
            inst fn set_IncludeInSchema(value: bool);
            inst fn set_IsAny(value: bool);
            inst fn set_IsNullable(value: bool);
            inst fn set_XmlType(value: __il::Gc<__il::Il2CppString>);
            inst fn set_XmlTypeNamespace(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
