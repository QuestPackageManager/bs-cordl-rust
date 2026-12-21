use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlSerializableServices")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlSerializableServices", feature = "System+Runtime+Serialization+XmlSerializableServices")]
    class XmlSerializableServices: __il::Il2CppObject {
        methods {
            static fn IsValidAttribute(xmlReader: __il::Gc<crate::System::Xml::XmlReader>) -> bool;
            static fn ReadNodes(xmlReader: __il::Gc<crate::System::Xml::XmlReader>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlNode>>>;
        }
    }
}
