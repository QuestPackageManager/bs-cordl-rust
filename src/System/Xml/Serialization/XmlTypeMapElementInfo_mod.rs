use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlTypeMapElementInfo")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlTypeMapElementInfo", feature = "System+Xml+Serialization+XmlTypeMapElementInfo")]
    class XmlTypeMapElementInfo: __il::Il2CppObject {
        fields {
            pub _elementName: __il::Gc<__il::Il2CppString>,
            pub _namespace: __il::Gc<__il::Il2CppString>,
            pub _form: crate::System::Xml::Schema::XmlSchemaForm,
            pub _member: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMember>,
            pub _choiceValue: __il::Gc<__il::Il2CppObject>,
            pub _isNullable: bool,
            pub _nestingLevel: i32,
            pub _mappedType: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>,
            pub _type: __il::Gc<crate::System::Xml::Serialization::TypeData>,
            pub _wrappedElement: bool,
            pub _explicitOrder: i32,
        }
        methods {
            virtual(0) fn Equals(other: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(member: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMember>, _cordl_type: __il::Gc<crate::System::Xml::Serialization::TypeData>);
            inst fn _ctor(member: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMember>, _cordl_type: __il::Gc<crate::System::Xml::Serialization::TypeData>) = ".ctor";
            inst fn get_ChoiceValue() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_DataTypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DataTypeNamespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ElementName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ExplicitOrder() -> i32;
            inst fn get_Form() -> crate::System::Xml::Schema::XmlSchemaForm;
            inst fn get_IsNullable() -> bool;
            inst fn get_IsTextElement() -> bool;
            inst fn get_IsUnnamedAnyElement() -> bool;
            inst fn get_MappedType() -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>;
            inst fn get_Member() -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapMember>;
            inst fn get_MultiReferenceType() -> bool;
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_TypeData() -> __il::Gc<crate::System::Xml::Serialization::TypeData>;
            inst fn get_WrappedElement() -> bool;
            inst fn set_ChoiceValue(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_ElementName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ExplicitOrder(value: i32);
            inst fn set_Form(value: crate::System::Xml::Schema::XmlSchemaForm);
            inst fn set_IsNullable(value: bool);
            inst fn set_IsTextElement(value: bool);
            inst fn set_IsUnnamedAnyElement(value: bool);
            inst fn set_MappedType(value: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>);
            inst fn set_Namespace(value: __il::Gc<__il::Il2CppString>);
            inst fn set_NestingLevel(value: i32);
            inst fn set_WrappedElement(value: bool);
        }
    }
}
