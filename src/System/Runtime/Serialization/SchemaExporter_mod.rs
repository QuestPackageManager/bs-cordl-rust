use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+SchemaExporter")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "SchemaExporter", feature = "System+Runtime+Serialization+SchemaExporter")]
    class SchemaExporter: __il::Il2CppObject {
        methods {
            static fn CreateAnyElementType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>;
            static fn CreateAnyType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>;
            static fn ExportActualType(typeName: __il::Gc<crate::System::Xml::XmlQualifiedName>, xmlDoc: __il::Gc<crate::System::Xml::XmlDocument>) -> __il::Gc<crate::System::Xml::XmlElement>;
            static fn GetSchemaAnnotation(nodes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlNode>>>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotation>;
            static fn GetXmlTypeInfo(_cordl_type: __il::Gc<crate::System::Type>, stableName: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlQualifiedName>>, xsdType: __il::ByRefMut<__il::Gc<crate::System::Xml::Schema::XmlSchemaType>>, hasRoot: __il::ByRefMut<bool>);
            static fn InvokeSchemaProviderMethod(clrType: __il::Gc<crate::System::Type>, schemas: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>, stableName: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlQualifiedName>>, xsdType: __il::ByRefMut<__il::Gc<crate::System::Xml::Schema::XmlSchemaType>>, hasRoot: __il::ByRefMut<bool>) -> bool;
            static fn IsSpecialXmlType(_cordl_type: __il::Gc<crate::System::Type>, typeName: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlQualifiedName>>, xsdType: __il::ByRefMut<__il::Gc<crate::System::Xml::Schema::XmlSchemaType>>, hasRoot: __il::ByRefMut<bool>) -> bool;
            static fn get_ActualTypeAnnotationName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
        }
    }
}
