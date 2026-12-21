use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlNodeReader")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlNodeReader", feature = "System+Xml+XmlNodeReader")]
    class XmlNodeReader: crate::System::Xml::XmlReader {
        implements {
            crate::System::Xml::IXmlNamespaceResolver,
        }
        fields {
            pub readerNav: __il::Gc<crate::System::Xml::XmlNodeReaderNavigator>,
            pub nodeType: crate::System::Xml::XmlNodeType,
            pub curDepth: i32,
            pub readState: crate::System::Xml::ReadState,
            pub fEOF: bool,
            pub bResolveEntity: bool,
            pub bStartFromDocument: bool,
            pub bInReadBinary: bool,
            pub readBinaryHelper: __il::Gc<crate::System::Xml::ReadContentAsBinaryHelper>,
        }
        methods {
            virtual(52) fn Close();
            inst fn FinishReadBinary();
            virtual(40) fn GetAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(41) fn GetAttribute_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(42) fn GetAttribute_i32_2(attributeIndex: i32) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            inst fn IsInReadingStates() -> bool;
            virtual(56) fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(43) fn MoveToAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(44) fn MoveToAttribute_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(45) fn MoveToAttribute_i32_2(attributeIndex: i32) = "MoveToAttribute";
            virtual(48) fn MoveToElement() -> bool;
            virtual(46) fn MoveToFirstAttribute() -> bool;
            virtual(47) fn MoveToNextAttribute() -> bool;
            ctor fn New(node: __il::Gc<crate::System::Xml::XmlNode>);
            inst fn ReSetReadingMarks();
            inst fn ReadAtZeroLevel(fSkipChildren: bool) -> bool;
            virtual(49) fn ReadAttributeValue() -> bool;
            virtual(60) fn ReadContentAsBase64(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32;
            virtual(61) fn ReadContentAsBinHex(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32;
            inst fn ReadForward(fSkipChildren: bool) -> bool;
            inst fn ReadNextNode(fSkipChildren: bool) -> bool;
            virtual(64) fn ReadString() -> __il::Gc<__il::Il2CppString>;
            virtual(50) fn Read_0() -> bool = "Read";
            inst fn Read__cordl_bool1(fSkipChildren: bool) -> bool = "Read";
            virtual(58) fn ResolveEntity();
            inst fn SetEndOfFile();
            virtual(54) fn Skip();
            inst fn System_Xml_IXmlNamespaceResolver_GetNamespacesInScope(scope: crate::System::Xml::XmlNamespaceScope) -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>> = "System.Xml.IXmlNamespaceResolver.GetNamespacesInScope";
            inst fn System_Xml_IXmlNamespaceResolver_LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "System.Xml.IXmlNamespaceResolver.LookupNamespace";
            inst fn System_Xml_IXmlNamespaceResolver_LookupPrefix(namespaceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "System.Xml.IXmlNamespaceResolver.LookupPrefix";
            inst fn _ctor(node: __il::Gc<crate::System::Xml::XmlNode>) = ".ctor";
            virtual(39) fn get_AttributeCount() -> i32;
            virtual(13) fn get_BaseURI() -> __il::Gc<__il::Il2CppString>;
            virtual(59) fn get_CanReadBinaryContent() -> bool;
            virtual(57) fn get_CanResolveEntity() -> bool;
            virtual(12) fn get_Depth() -> i32;
            virtual(75) fn get_DtdInfo() -> __il::Gc<crate::System::Xml::IDtdInfo>;
            virtual(51) fn get_EOF() -> bool;
            virtual(72) fn get_HasAttributes() -> bool;
            virtual(15) fn get_IsDefault() -> bool;
            virtual(14) fn get_IsEmptyElement() -> bool;
            virtual(8) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(55) fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
            virtual(9) fn get_NamespaceURI() -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            virtual(10) fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            virtual(53) fn get_ReadState() -> crate::System::Xml::ReadState;
            virtual(19) fn get_SchemaInfo() -> __il::Gc<crate::System::Xml::Schema::IXmlSchemaInfo>;
            virtual(11) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(18) fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            virtual(17) fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
        }
    }
}
