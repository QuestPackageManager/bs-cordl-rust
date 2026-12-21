use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlArrayItemAttributes")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlArrayItemAttributes", feature = "System+Xml+Serialization+XmlArrayItemAttributes")]
    class XmlArrayItemAttributes: crate::System::Collections::CollectionBase {
        methods {
            inst fn Add(attribute: __il::Gc<crate::System::Xml::Serialization::XmlArrayItemAttribute>) -> i32;
            inst fn AddKeyHash(sb: __il::Gc<crate::System::Text::StringBuilder>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Item(index: i32) -> __il::Gc<crate::System::Xml::Serialization::XmlArrayItemAttribute>;
        }
    }
}
