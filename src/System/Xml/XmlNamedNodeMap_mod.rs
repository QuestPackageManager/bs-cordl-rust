use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlNamedNodeMap")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlNamedNodeMap", feature = "System+Xml+XmlNamedNodeMap")]
    class XmlNamedNodeMap: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub parent: __il::Gc<crate::System::Xml::XmlNode>,
            pub nodes: crate::System::Xml::XmlNamedNodeMap_SmallXmlNodeList,
        }
        types {
            #[cfg(feature = "System+Xml+XmlNamedNodeMap+SmallXmlNodeList")]
            pub SmallXmlNodeList = crate::System::Xml::XmlNamedNodeMap_SmallXmlNodeList;
        }
        methods {
            virtual(9) fn AddNode(node: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(10) fn AddNodeForLoad(node: __il::Gc<crate::System::Xml::XmlNode>, doc: __il::Gc<crate::System::Xml::XmlDocument>) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn FindNodeOffset_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> i32 = "FindNodeOffset";
            inst fn FindNodeOffset_Il2CppString1(localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> i32 = "FindNodeOffset";
            virtual(8) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(5) fn GetNamedItem(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(12) fn InsertNodeAt(i: i32, node: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            ctor fn New(parent: __il::Gc<crate::System::Xml::XmlNode>);
            virtual(11) fn RemoveNodeAt(i: i32) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn ReplaceNodeAt(i: i32, node: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(6) fn SetNamedItem(node: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn _ctor(parent: __il::Gc<crate::System::Xml::XmlNode>) = ".ctor";
            virtual(7) fn get_Count() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlNamedNodeMap+SmallXmlNodeList")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlNamedNodeMap/SmallXmlNodeList", feature = "System+Xml+XmlNamedNodeMap+SmallXmlNodeList")]
    struct XmlNamedNodeMap_SmallXmlNodeList {
        fields {
            pub field: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "System+Xml+XmlNamedNodeMap+SmallXmlNodeList+SingleObjectEnumerator")]
            pub SingleObjectEnumerator = crate::System::Xml::XmlNamedNodeMap_SmallXmlNodeList_SingleObjectEnumerator;
        }
        methods {
            inst fn Add(value: __il::Gc<__il::Il2CppObject>);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn Insert(index: i32, value: __il::Gc<__il::Il2CppObject>);
            inst fn RemoveAt(index: i32);
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlNamedNodeMap+SmallXmlNodeList+SingleObjectEnumerator")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlNamedNodeMap/SmallXmlNodeList/SingleObjectEnumerator", feature = "System+Xml+XmlNamedNodeMap+SmallXmlNodeList+SingleObjectEnumerator")]
    class XmlNamedNodeMap_SmallXmlNodeList_SingleObjectEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub loneValue: __il::Gc<__il::Il2CppObject>,
            pub position: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(value: __il::Gc<__il::Il2CppObject>);
            inst fn Reset();
            inst fn _ctor(value: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
