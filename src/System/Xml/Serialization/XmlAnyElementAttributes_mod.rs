use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlAnyElementAttributes")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlAnyElementAttributes", feature = "System+Xml+Serialization+XmlAnyElementAttributes")]
    class XmlAnyElementAttributes: crate::System::Collections::CollectionBase {
        methods {
            inst fn Add(attribute: __il::Gc<crate::System::Xml::Serialization::XmlAnyElementAttribute>) -> i32;
            inst fn AddKeyHash(sb: __il::Gc<crate::System::Text::StringBuilder>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Item(index: i32) -> __il::Gc<crate::System::Xml::Serialization::XmlAnyElementAttribute>;
            inst fn get_Order() -> i32;
        }
    }
}
