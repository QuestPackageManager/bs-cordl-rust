use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlAttributeCollection")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlAttributeCollection", feature = "System+Xml+XmlAttributeCollection")]
    class XmlAttributeCollection: crate::System::Xml::XmlNamedNodeMap {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(9) fn AddNode(node: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn Append(node: __il::Gc<crate::System::Xml::XmlAttribute>) -> __il::Gc<crate::System::Xml::XmlAttribute>;
            inst fn Detach(attr: __il::Gc<crate::System::Xml::XmlAttribute>);
            inst fn FindNodeOffsetNS(node: __il::Gc<crate::System::Xml::XmlAttribute>) -> i32;
            virtual(12) fn InsertNodeAt(i: i32, node: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn InsertParentIntoElementIdAttrMap(attr: __il::Gc<crate::System::Xml::XmlAttribute>);
            inst fn InternalAppendAttribute(node: __il::Gc<crate::System::Xml::XmlAttribute>) -> __il::Gc<crate::System::Xml::XmlAttribute>;
            ctor fn New(parent: __il::Gc<crate::System::Xml::XmlNode>);
            inst fn PrepareParentInElementIdAttrMap(attrPrefix: __il::Gc<__il::Il2CppString>, attrLocalName: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn Remove(node: __il::Gc<crate::System::Xml::XmlAttribute>) -> __il::Gc<crate::System::Xml::XmlAttribute>;
            inst fn RemoveAll();
            inst fn RemoveAt(i: i32) -> __il::Gc<crate::System::Xml::XmlAttribute>;
            inst fn RemoveDuplicateAttribute(attr: __il::Gc<crate::System::Xml::XmlAttribute>) -> i32;
            virtual(11) fn RemoveNodeAt(i: i32) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn RemoveParentFromElementIdAttrMap(attr: __il::Gc<crate::System::Xml::XmlAttribute>);
            inst fn ResetParentInElementIdAttrMap(oldVal: __il::Gc<__il::Il2CppString>, newVal: __il::Gc<__il::Il2CppString>);
            virtual(6) fn SetNamedItem(node: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_Count() -> i32 = "System.Collections.ICollection.get_Count";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn _ctor(parent: __il::Gc<crate::System::Xml::XmlNode>) = ".ctor";
            inst fn get_ItemOf_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlAttribute> = "get_ItemOf";
            inst fn get_ItemOf_Il2CppString_Il2CppString2(localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlAttribute> = "get_ItemOf";
            inst fn get_ItemOf_i32_0(i: i32) -> __il::Gc<crate::System::Xml::XmlAttribute> = "get_ItemOf";
        }
    }
}
