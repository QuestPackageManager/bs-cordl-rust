use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlElementAttributes")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlElementAttributes", feature = "System+Xml+Serialization+XmlElementAttributes")]
    class XmlElementAttributes: crate::System::Collections::CollectionBase {
        methods {
            inst fn Add(attribute: __il::Gc<crate::System::Xml::Serialization::XmlElementAttribute>) -> i32;
            inst fn AddKeyHash(sb: __il::Gc<crate::System::Text::StringBuilder>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Item(index: i32) -> __il::Gc<crate::System::Xml::Serialization::XmlElementAttribute>;
            inst fn get_Order() -> i32;
        }
    }
}
