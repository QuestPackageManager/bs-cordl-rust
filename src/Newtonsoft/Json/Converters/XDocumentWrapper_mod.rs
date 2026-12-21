use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+XDocumentWrapper")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "XDocumentWrapper", feature = "Newtonsoft+Json+Converters+XDocumentWrapper")]
    class XDocumentWrapper: crate::Newtonsoft::Json::Converters::XContainerWrapper {
        implements {
            crate::Newtonsoft::Json::Converters::IXmlDocument,
            crate::Newtonsoft::Json::Converters::IXmlNode,
        }
        methods {
            virtual(21) fn AppendChild(newChild: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            inst fn CreateAttribute_Il2CppString1(qualifiedName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode> = "CreateAttribute";
            inst fn CreateAttribute_Il2CppString_Il2CppString0(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode> = "CreateAttribute";
            inst fn CreateCDataSection(data: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            inst fn CreateComment(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            inst fn CreateElement_Il2CppString0(elementName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlElement> = "CreateElement";
            inst fn CreateElement_Il2CppString1(qualifiedName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlElement> = "CreateElement";
            inst fn CreateProcessingInstruction(target: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            inst fn CreateSignificantWhitespace(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            inst fn CreateTextNode(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            inst fn CreateWhitespace(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            inst fn CreateXmlDeclaration(version: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<__il::Il2CppString>, standalone: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            inst fn CreateXmlDocumentType(name: __il::Gc<__il::Il2CppString>, publicId: __il::Gc<__il::Il2CppString>, systemId: __il::Gc<__il::Il2CppString>, internalSubset: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            ctor fn New(document: __il::Gc<crate::System::Xml::Linq::XDocument>);
            inst fn _ctor(document: __il::Gc<crate::System::Xml::Linq::XDocument>) = ".ctor";
            virtual(16) fn get_ChildNodes() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>>>;
            inst fn get_Document() -> __il::Gc<crate::System::Xml::Linq::XDocument>;
            inst fn get_DocumentElement() -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlElement>;
            virtual(23) fn get_HasChildNodes() -> bool;
        }
    }
}
