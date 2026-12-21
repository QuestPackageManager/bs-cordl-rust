use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlChildNodes")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlChildNodes", feature = "System+Xml+XmlChildNodes")]
    class XmlChildNodes: crate::System::Xml::XmlNodeList {
        fields {
            pub container: __il::Gc<crate::System::Xml::XmlNode>,
        }
        methods {
            virtual(8) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(6) fn Item(i: i32) -> __il::Gc<crate::System::Xml::XmlNode>;
            ctor fn New(container: __il::Gc<crate::System::Xml::XmlNode>);
            inst fn _ctor(container: __il::Gc<crate::System::Xml::XmlNode>) = ".ctor";
            virtual(7) fn get_Count() -> i32;
        }
    }
}
