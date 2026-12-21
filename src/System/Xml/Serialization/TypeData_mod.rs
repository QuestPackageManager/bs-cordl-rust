use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+TypeData")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "TypeData", feature = "System+Xml+Serialization+TypeData")]
    class TypeData: __il::Il2CppObject {
        fields {
            pub _cordl_type: __il::Gc<crate::System::Type>,
            pub elementName: __il::Gc<__il::Il2CppString>,
            pub sType: crate::System::Xml::Serialization::SchemaTypes,
            pub listItemType: __il::Gc<crate::System::Type>,
            pub typeName: __il::Gc<__il::Il2CppString>,
            pub fullTypeName: __il::Gc<__il::Il2CppString>,
            pub listItemTypeData: __il::Gc<crate::System::Xml::Serialization::TypeData>,
            pub mappedType: __il::Gc<crate::System::Xml::Serialization::TypeData>,
            pub facet: __il::Gc<crate::System::Xml::Schema::XmlSchemaPatternFacet>,
            pub typeConvertor: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub hasPublicConstructor: bool,
            pub nullableOverride: bool,
        }
        methods {
            inst fn ConvertForAssignment(value: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>);
            static fn CreateMissingAddMethodException(_cordl_type: __il::Gc<crate::System::Type>, inheritFrom: __il::Gc<__il::Il2CppString>, argumentType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::InvalidOperationException>;
            static fn GetGenericListItemType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn GetIndexerProperty(collectionType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Reflection::PropertyInfo>;
            inst fn LookupTypeConvertor();
            ctor fn New_TypeData_XmlSchemaPatternFacet1(_cordl_type: __il::Gc<crate::System::Type>, elementName: __il::Gc<__il::Il2CppString>, isPrimitive: bool, mappedType: __il::Gc<crate::System::Xml::Serialization::TypeData>, facet: __il::Gc<crate::System::Xml::Schema::XmlSchemaPatternFacet>);
            ctor fn New_Type_Il2CppString__cordl_bool0(_cordl_type: __il::Gc<crate::System::Type>, elementName: __il::Gc<__il::Il2CppString>, isPrimitive: bool);
            inst fn _ctor_TypeData_XmlSchemaPatternFacet1(_cordl_type: __il::Gc<crate::System::Type>, elementName: __il::Gc<__il::Il2CppString>, isPrimitive: bool, mappedType: __il::Gc<crate::System::Xml::Serialization::TypeData>, facet: __il::Gc<crate::System::Xml::Schema::XmlSchemaPatternFacet>) = ".ctor";
            inst fn _ctor_Type_Il2CppString__cordl_bool0(_cordl_type: __il::Gc<crate::System::Type>, elementName: __il::Gc<__il::Il2CppString>, isPrimitive: bool) = ".ctor";
            inst fn get_FullTypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_HasPublicConstructor() -> bool;
            inst fn get_IsComplexType() -> bool;
            inst fn get_IsListType() -> bool;
            inst fn get_IsNullable() -> bool;
            inst fn get_IsValueType() -> bool;
            inst fn get_IsXsdType() -> bool;
            inst fn get_ListItemType() -> __il::Gc<crate::System::Type>;
            inst fn get_ListItemTypeData() -> __il::Gc<crate::System::Xml::Serialization::TypeData>;
            inst fn get_SchemaType() -> crate::System::Xml::Serialization::SchemaTypes;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
            inst fn get_TypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_XmlType() -> __il::Gc<__il::Il2CppString>;
            inst fn set_IsNullable(value: bool);
        }
    }
}
