use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlSerializerFactory")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlSerializerFactory", feature = "System+Xml+Serialization+XmlSerializerFactory")]
    class XmlSerializerFactory: __il::Il2CppObject {
        methods {
            inst fn CreateSerializer_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Xml::Serialization::XmlSerializer> = "CreateSerializer";
            inst fn CreateSerializer_XmlAttributeOverrides_Il2CppArray_XmlRootAttribute_Il2CppString2(_cordl_type: __il::Gc<crate::System::Type>, overrides: __il::Gc<crate::System::Xml::Serialization::XmlAttributeOverrides>, extraTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, root: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>, defaultNamespace: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Serialization::XmlSerializer> = "CreateSerializer";
            inst fn CreateSerializer_XmlRootAttribute1(_cordl_type: __il::Gc<crate::System::Type>, root: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>) -> __il::Gc<crate::System::Xml::Serialization::XmlSerializer> = "CreateSerializer";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
