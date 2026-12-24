use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+IXmlDocument")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "IXmlDocument", feature = "Newtonsoft+Json+Converters+IXmlDocument")]
    interface IXmlDocument, contract = IXmlDocument_Methods {
        implements {
            crate::Newtonsoft::Json::Converters::IXmlNode,
        }
        methods {
            virtual(11) fn CreateAttribute_Il2CppString1(qualifiedName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode> = "CreateAttribute";
            virtual(10) fn CreateAttribute_Il2CppString_Il2CppString0(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode> = "CreateAttribute";
            virtual(2) fn CreateCDataSection(data: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            virtual(0) fn CreateComment(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            virtual(8) fn CreateElement_Il2CppString0(elementName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlElement> = "CreateElement";
            virtual(9) fn CreateElement_Il2CppString1(qualifiedName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlElement> = "CreateElement";
            virtual(7) fn CreateProcessingInstruction(target: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            virtual(4) fn CreateSignificantWhitespace(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            virtual(1) fn CreateTextNode(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            virtual(3) fn CreateWhitespace(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            virtual(5) fn CreateXmlDeclaration(version: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<__il::Il2CppString>, standalone: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            virtual(6) fn CreateXmlDocumentType(name: __il::Gc<__il::Il2CppString>, publicId: __il::Gc<__il::Il2CppString>, systemId: __il::Gc<__il::Il2CppString>, internalSubset: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            virtual(12) fn get_DocumentElement() -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlElement>;
        }
    }
}
