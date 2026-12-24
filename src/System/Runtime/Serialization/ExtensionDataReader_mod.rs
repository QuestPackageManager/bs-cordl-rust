use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ExtensionDataReader")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ExtensionDataReader", feature = "System+Runtime+Serialization+ExtensionDataReader")]
    class ExtensionDataReader: crate::System::Xml::XmlReader {
        fields {
            pub cache: __il::Gc<crate::System::Collections::Hashtable>,
            pub elements: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::Serialization::ElementData>>>,
            pub element: __il::Gc<crate::System::Runtime::Serialization::ElementData>,
            pub nextElement: __il::Gc<crate::System::Runtime::Serialization::ElementData>,
            pub readState: crate::System::Xml::ReadState,
            pub internalNodeType: crate::System::Runtime::Serialization::ExtensionDataReader_ExtensionDataNodeType,
            pub nodeType: crate::System::Xml::XmlNodeType,
            pub depth: i32,
            pub localName: __il::Gc<__il::Il2CppString>,
            pub ns: __il::Gc<__il::Il2CppString>,
            pub prefix: __il::Gc<__il::Il2CppString>,
            pub value: __il::Gc<__il::Il2CppString>,
            pub attributeCount: i32,
            pub attributeIndex: i32,
            pub xmlNodeReader: __il::Gc<crate::System::Xml::XmlNodeReader>,
            pub deserializedDataNodes: __il::Gc<crate::System::Collections::Generic::Queue_1<__il::Gc<crate::System::Runtime::Serialization::IDataNode>>>,
            pub context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>,
        }
        types {
            #[cfg(feature = "System+Runtime+Serialization+ExtensionDataReader+ExtensionDataNodeType")]
            pub ExtensionDataNodeType = crate::System::Runtime::Serialization::ExtensionDataReader_ExtensionDataNodeType;
        }
        methods {
            inst fn AddDeserializedDataNode(node: __il::Gc<crate::System::Runtime::Serialization::IDataNode>);
            static fn AddPrefix(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            inst fn CheckIfNodeHandled(node: __il::Gc<crate::System::Runtime::Serialization::IDataNode>) -> bool;
            virtual(52) fn Close();
            virtual(40) fn GetAttribute_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(41) fn GetAttribute_Il2CppString_Il2CppString0(name: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(42) fn GetAttribute_i32_2(i: i32) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            inst fn GetCurrentNode() -> __il::Gc<crate::System::Runtime::Serialization::IDataNode>;
            inst fn GetNextElement() -> __il::Gc<crate::System::Runtime::Serialization::ElementData>;
            static fn GetPrefix(ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GrowElementsIfNeeded();
            inst fn IsElementNode(nodeType: crate::System::Runtime::Serialization::ExtensionDataReader_ExtensionDataNodeType) -> bool;
            virtual(56) fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn MoveNext(dataNode: __il::Gc<crate::System::Runtime::Serialization::IDataNode>);
            inst fn MoveNextInClass(dataNode: __il::Gc<crate::System::Runtime::Serialization::ClassDataNode>);
            inst fn MoveNextInCollection(dataNode: __il::Gc<crate::System::Runtime::Serialization::CollectionDataNode>);
            inst fn MoveNextInISerializable(dataNode: __il::Gc<crate::System::Runtime::Serialization::ISerializableDataNode>);
            inst fn MoveNextInXml(dataNode: __il::Gc<crate::System::Runtime::Serialization::XmlDataNode>);
            virtual(43) fn MoveToAttribute_Il2CppString2(name: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(44) fn MoveToAttribute_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(45) fn MoveToAttribute_i32_0(index: i32) = "MoveToAttribute";
            inst fn MoveToDeserializedObject(dataNode: __il::Gc<crate::System::Runtime::Serialization::IDataNode>);
            virtual(48) fn MoveToElement() -> bool;
            virtual(46) fn MoveToFirstAttribute() -> bool;
            virtual(47) fn MoveToNextAttribute() -> bool;
            inst fn MoveToText(_cordl_type: __il::Gc<crate::System::Type>, dataNode: __il::Gc<crate::System::Runtime::Serialization::IDataNode>, isTypedNode: bool) -> bool;
            ctor fn New(context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>);
            inst fn PopElement();
            inst fn PushElement();
            virtual(50) fn Read() -> bool;
            virtual(49) fn ReadAttributeValue() -> bool;
            inst fn Reset();
            virtual(58) fn ResolveEntity();
            inst fn SetDataNode(dataNode: __il::Gc<crate::System::Runtime::Serialization::IDataNode>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            inst fn SetDeserializedValue(obj: __il::Gc<__il::Il2CppObject>);
            inst fn SetElement();
            inst fn SetNextElement(node: __il::Gc<crate::System::Runtime::Serialization::IDataNode>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, prefix: __il::Gc<__il::Il2CppString>);
            virtual(54) fn Skip();
            inst fn _ctor(context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>) = ".ctor";
            virtual(39) fn get_AttributeCount() -> i32;
            virtual(13) fn get_BaseURI() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn get_Depth() -> i32;
            virtual(51) fn get_EOF() -> bool;
            virtual(15) fn get_IsDefault() -> bool;
            virtual(14) fn get_IsEmptyElement() -> bool;
            inst fn get_IsXmlDataNode() -> bool;
            virtual(8) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(55) fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
            virtual(9) fn get_NamespaceURI() -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            virtual(10) fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            virtual(16) fn get_QuoteChar() -> __il::Il2CppChar;
            virtual(53) fn get_ReadState() -> crate::System::Xml::ReadState;
            virtual(11) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(18) fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            virtual(17) fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+ExtensionDataReader+ExtensionDataNodeType"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ExtensionDataReader/ExtensionDataNodeType")]
    enum ExtensionDataReader_ExtensionDataNodeType: i32 {
        Element = 1i32,
        EndElement = 2i32,
        None = 0i32,
        NullElement = 6i32,
        ReferencedElement = 5i32,
        Text = 3i32,
        Xml = 4i32,
    }
}
