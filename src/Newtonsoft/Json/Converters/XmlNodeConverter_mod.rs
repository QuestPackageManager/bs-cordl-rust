use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+XmlNodeConverter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "XmlNodeConverter", feature = "Newtonsoft+Json+Converters+XmlNodeConverter")]
    class XmlNodeConverter: crate::Newtonsoft::Json::JsonConverter {
        fields {
            pub _DeserializeRootElementName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _WriteArrayAttribute_k__BackingField: bool,
            pub _OmitRootObject_k__BackingField: bool,
            pub _EncodeSpecialCharacters_k__BackingField: bool,
        }
        consts {
            CDataName: &'static str = "#cdata-section";
            CommentName: &'static str = "#comment";
            DeclarationName: &'static str = "?xml";
            JsonNamespaceUri: &'static str = "http://james.newtonking.com/projects/json";
            SignificantWhitespaceName: &'static str = "#significant-whitespace";
            TextName: &'static str = "#text";
            WhitespaceName: &'static str = "#whitespace";
        }
        methods {
            static fn AddAttribute(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, document: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlDocument>, currentNode: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>, propertyName: __il::Gc<__il::Il2CppString>, attributeName: __il::Gc<__il::Il2CppString>, manager: __il::Gc<crate::System::Xml::XmlNamespaceManager>, attributePrefix: __il::Gc<__il::Il2CppString>);
            inst fn AddJsonArrayAttribute(element: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlElement>, document: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlDocument>);
            static fn AllSameName(node: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>) -> bool;
            virtual(6) fn CanConvert(valueType: __il::Gc<crate::System::Type>) -> bool;
            static fn ConvertTokenToXmlValue(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> __il::Gc<__il::Il2CppString>;
            inst fn CreateDocumentType(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, document: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlDocument>, currentNode: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>);
            inst fn CreateElement_Il2CppString_Il2CppString_XmlNamespaceManager1(elementName: __il::Gc<__il::Il2CppString>, document: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlDocument>, elementPrefix: __il::Gc<__il::Il2CppString>, manager: __il::Gc<crate::System::Xml::XmlNamespaceManager>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlElement> = "CreateElement";
            inst fn CreateElement_JsonReader_IXmlNode_Il2CppString_XmlNamespaceManager_Il2CppString_Dictionary_2_0(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, document: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlDocument>, currentNode: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>, elementName: __il::Gc<__il::Il2CppString>, manager: __il::Gc<crate::System::Xml::XmlNamespaceManager>, elementPrefix: __il::Gc<__il::Il2CppString>, attributeNameValues: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>) = "CreateElement";
            inst fn CreateInstruction(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, document: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlDocument>, currentNode: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>, propertyName: __il::Gc<__il::Il2CppString>);
            inst fn DeserializeNode(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, document: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlDocument>, manager: __il::Gc<crate::System::Xml::XmlNamespaceManager>, currentNode: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>);
            inst fn DeserializeValue(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, document: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlDocument>, manager: __il::Gc<crate::System::Xml::XmlNamespaceManager>, propertyName: __il::Gc<__il::Il2CppString>, currentNode: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>);
            inst fn GetPropertyName(node: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>, manager: __il::Gc<crate::System::Xml::XmlNamespaceManager>) -> __il::Gc<__il::Il2CppString>;
            inst fn IsArray(node: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>) -> bool;
            inst fn IsNamespaceAttribute(attributeName: __il::Gc<__il::Il2CppString>, prefix: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn IsXObject(valueType: __il::Gc<crate::System::Type>) -> bool;
            inst fn IsXmlNode(valueType: __il::Gc<crate::System::Type>) -> bool;
            ctor fn New();
            inst fn PushParentNamespaces(node: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>, manager: __il::Gc<crate::System::Xml::XmlNamespaceManager>);
            inst fn ReadArrayElements(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, document: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlDocument>, propertyName: __il::Gc<__il::Il2CppString>, currentNode: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>, manager: __il::Gc<crate::System::Xml::XmlNamespaceManager>);
            inst fn ReadAttributeElements(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, manager: __il::Gc<crate::System::Xml::XmlNamespaceManager>) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
            inst fn ReadElement(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, document: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlDocument>, currentNode: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>, propertyName: __il::Gc<__il::Il2CppString>, manager: __il::Gc<crate::System::Xml::XmlNamespaceManager>);
            virtual(5) fn ReadJson(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ResolveFullName(node: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>, manager: __il::Gc<crate::System::Xml::XmlNamespaceManager>) -> __il::Gc<__il::Il2CppString>;
            inst fn SerializeGroupedNodes(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, node: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>, manager: __il::Gc<crate::System::Xml::XmlNamespaceManager>, writePropertyName: bool);
            inst fn SerializeNode(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, node: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>, manager: __il::Gc<crate::System::Xml::XmlNamespaceManager>, writePropertyName: bool);
            inst fn ShouldReadInto(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> bool;
            inst fn ValueAttributes(c: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>>>) -> bool;
            inst fn WrapXml(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            inst fn WriteGroupedNodes_IXmlNode1(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, manager: __il::Gc<crate::System::Xml::XmlNamespaceManager>, writePropertyName: bool, node: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>, elementNames: __il::Gc<__il::Il2CppString>) = "WriteGroupedNodes";
            inst fn WriteGroupedNodes_List_1_0(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, manager: __il::Gc<crate::System::Xml::XmlNamespaceManager>, writePropertyName: bool, groupedNodes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>>>, elementNames: __il::Gc<__il::Il2CppString>) = "WriteGroupedNodes";
            virtual(4) fn WriteJson(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            inst fn _ctor() = ".ctor";
            inst fn get_DeserializeRootElementName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_EncodeSpecialCharacters() -> bool;
            inst fn get_OmitRootObject() -> bool;
            inst fn get_WriteArrayAttribute() -> bool;
            inst fn set_DeserializeRootElementName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_EncodeSpecialCharacters(value: bool);
            inst fn set_OmitRootObject(value: bool);
            inst fn set_WriteArrayAttribute(value: bool);
        }
    }
}
