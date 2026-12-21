use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlSerializableMapping")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlSerializableMapping", feature = "System+Xml+Serialization+XmlSerializableMapping")]
    class XmlSerializableMapping: crate::System::Xml::Serialization::XmlTypeMapping {
        fields {
            pub _schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>,
            pub _schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>,
            pub _schemaTypeName: __il::Gc<crate::System::Xml::XmlQualifiedName>,
        }
        methods {
            ctor fn New(root: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>, elementName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, typeData: __il::Gc<crate::System::Xml::Serialization::TypeData>, xmlType: __il::Gc<__il::Il2CppString>, xmlTypeNamespace: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(root: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>, elementName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, typeData: __il::Gc<crate::System::Xml::Serialization::TypeData>, xmlType: __il::Gc<__il::Il2CppString>, xmlTypeNamespace: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
