use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+XElement")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "XElement", feature = "System+Xml+Linq+XElement")]
    class XElement: crate::System::Xml::Linq::XContainer {
        implements {
            crate::System::Xml::Serialization::IXmlSerializable,
        }
        fields {
            pub name: __il::Gc<crate::System::Xml::Linq::XName>,
            pub lastAttr: __il::Gc<crate::System::Xml::Linq::XAttribute>,
        }
        methods {
            virtual(11) fn AddAttribute(a: __il::Gc<crate::System::Xml::Linq::XAttribute>);
            virtual(12) fn AddAttributeSkipNotify(a: __il::Gc<crate::System::Xml::Linq::XAttribute>);
            inst fn AppendAttribute(a: __il::Gc<crate::System::Xml::Linq::XAttribute>);
            inst fn AppendAttributeSkipNotify(a: __il::Gc<crate::System::Xml::Linq::XAttribute>);
            inst fn Attribute(name: __il::Gc<crate::System::Xml::Linq::XName>) -> __il::Gc<crate::System::Xml::Linq::XAttribute>;
            inst fn Attributes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Xml::Linq::XAttribute>>>;
            virtual(10) fn CloneNode() -> __il::Gc<crate::System::Xml::Linq::XNode>;
            inst fn GetAttributes(name: __il::Gc<crate::System::Xml::Linq::XName>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Xml::Linq::XAttribute>>>;
            inst fn GetNamespaceOfPrefixInScope(prefix: __il::Gc<__il::Il2CppString>, outOfScope: __il::Gc<crate::System::Xml::Linq::XElement>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetPrefixOfNamespace(ns: __il::Gc<crate::System::Xml::Linq::XNamespace>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New_XElement1(other: __il::Gc<crate::System::Xml::Linq::XElement>);
            ctor fn New_XName0(name: __il::Gc<crate::System::Xml::Linq::XName>);
            ctor fn New_XStreamingElement2(other: __il::Gc<crate::System::Xml::Linq::XStreamingElement>);
            inst fn ReadElementFrom(r: __il::Gc<crate::System::Xml::XmlReader>, o: crate::System::Xml::Linq::LoadOptions);
            inst fn ReadElementFromImpl(r: __il::Gc<crate::System::Xml::XmlReader>, o: crate::System::Xml::Linq::LoadOptions);
            inst fn SetEndElementLineInfo(lineNumber: i32, linePosition: i32);
            inst fn System_Xml_Serialization_IXmlSerializable_GetSchema() -> __il::Gc<crate::System::Xml::Schema::XmlSchema> = "System.Xml.Serialization.IXmlSerializable.GetSchema";
            inst fn System_Xml_Serialization_IXmlSerializable_ReadXml(reader: __il::Gc<crate::System::Xml::XmlReader>) = "System.Xml.Serialization.IXmlSerializable.ReadXml";
            inst fn System_Xml_Serialization_IXmlSerializable_WriteXml(writer: __il::Gc<crate::System::Xml::XmlWriter>) = "System.Xml.Serialization.IXmlSerializable.WriteXml";
            virtual(13) fn ValidateNode(node: __il::Gc<crate::System::Xml::Linq::XNode>, previous: __il::Gc<crate::System::Xml::Linq::XNode>);
            virtual(8) fn WriteTo(writer: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor_XElement1(other: __il::Gc<crate::System::Xml::Linq::XElement>) = ".ctor";
            inst fn _ctor_XName0(name: __il::Gc<crate::System::Xml::Linq::XName>) = ".ctor";
            inst fn _ctor_XStreamingElement2(other: __il::Gc<crate::System::Xml::Linq::XStreamingElement>) = ".ctor";
            inst fn get_HasAttributes() -> bool;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Name() -> __il::Gc<crate::System::Xml::Linq::XName>;
            virtual(7) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
