use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlDocument")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlDocument", feature = "System+Xml+XmlDocument")]
    class XmlDocument: crate::System::Xml::XmlNode {
        fields {
            pub implementation: __il::Gc<crate::System::Xml::XmlImplementation>,
            pub domNameTable: __il::Gc<crate::System::Xml::DomNameTable>,
            pub lastChild: __il::Gc<crate::System::Xml::XmlLinkedNode>,
            pub entities: __il::Gc<crate::System::Xml::XmlNamedNodeMap>,
            pub htElementIdMap: __il::Gc<crate::System::Collections::Hashtable>,
            pub htElementIDAttrDecl: __il::Gc<crate::System::Collections::Hashtable>,
            pub schemaInfo: __il::Gc<crate::System::Xml::Schema::SchemaInfo>,
            pub schemas: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>,
            pub reportValidity: bool,
            pub actualLoadingStatus: bool,
            pub onNodeInsertingDelegate: __il::Gc<crate::System::Xml::XmlNodeChangedEventHandler>,
            pub onNodeInsertedDelegate: __il::Gc<crate::System::Xml::XmlNodeChangedEventHandler>,
            pub onNodeRemovingDelegate: __il::Gc<crate::System::Xml::XmlNodeChangedEventHandler>,
            pub onNodeRemovedDelegate: __il::Gc<crate::System::Xml::XmlNodeChangedEventHandler>,
            pub onNodeChangingDelegate: __il::Gc<crate::System::Xml::XmlNodeChangedEventHandler>,
            pub onNodeChangedDelegate: __il::Gc<crate::System::Xml::XmlNodeChangedEventHandler>,
            pub fEntRefNodesPresent: bool,
            pub fCDataNodesPresent: bool,
            pub preserveWhitespace: bool,
            pub isLoading: bool,
            pub strDocumentName: __il::Gc<__il::Il2CppString>,
            pub strDocumentFragmentName: __il::Gc<__il::Il2CppString>,
            pub strCommentName: __il::Gc<__il::Il2CppString>,
            pub strTextName: __il::Gc<__il::Il2CppString>,
            pub strCDataSectionName: __il::Gc<__il::Il2CppString>,
            pub strEntityName: __il::Gc<__il::Il2CppString>,
            pub strID: __il::Gc<__il::Il2CppString>,
            pub strXmlns: __il::Gc<__il::Il2CppString>,
            pub strXml: __il::Gc<__il::Il2CppString>,
            pub strSpace: __il::Gc<__il::Il2CppString>,
            pub strLang: __il::Gc<__il::Il2CppString>,
            pub strEmpty: __il::Gc<__il::Il2CppString>,
            pub strNonSignificantWhitespaceName: __il::Gc<__il::Il2CppString>,
            pub strSignificantWhitespaceName: __il::Gc<__il::Il2CppString>,
            pub strReservedXmlns: __il::Gc<__il::Il2CppString>,
            pub strReservedXml: __il::Gc<__il::Il2CppString>,
            pub baseURI: __il::Gc<__il::Il2CppString>,
            pub resolver: __il::Gc<crate::System::Xml::XmlResolver>,
            pub bSetResolver: bool,
            pub objLock: __il::Gc<__il::Il2CppObject>,
            pub namespaceXml: __il::Gc<crate::System::Xml::XmlAttribute>,
        }
        methods {
            inst fn AddAttrXmlName(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>, schemaInfo: __il::Gc<crate::System::Xml::Schema::IXmlSchemaInfo>) -> __il::Gc<crate::System::Xml::XmlName>;
            inst fn AddDefaultAttributes(elem: __il::Gc<crate::System::Xml::XmlElement>);
            inst fn AddElementWithId(id: __il::Gc<__il::Il2CppString>, elem: __il::Gc<crate::System::Xml::XmlElement>);
            inst fn AddIdInfo(eleName: __il::Gc<crate::System::Xml::XmlName>, attrName: __il::Gc<crate::System::Xml::XmlName>) -> bool;
            inst fn AddXmlName(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>, schemaInfo: __il::Gc<crate::System::Xml::Schema::IXmlSchemaInfo>) -> __il::Gc<crate::System::Xml::XmlName>;
            virtual(53) fn AfterEvent(args: __il::Gc<crate::System::Xml::XmlNodeChangedEventArgs>);
            virtual(27) fn AppendChildForLoad(newChild: __il::Gc<crate::System::Xml::XmlNode>, doc: __il::Gc<crate::System::Xml::XmlDocument>) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(52) fn BeforeEvent(args: __il::Gc<crate::System::Xml::XmlNodeChangedEventArgs>);
            virtual(30) fn CanInsertAfter(newChild: __il::Gc<crate::System::Xml::XmlNode>, refChild: __il::Gc<crate::System::Xml::XmlNode>) -> bool;
            virtual(29) fn CanInsertBefore(newChild: __il::Gc<crate::System::Xml::XmlNode>, refChild: __il::Gc<crate::System::Xml::XmlNode>) -> bool;
            static fn CheckName(name: __il::Gc<__il::Il2CppString>);
            virtual(32) fn CloneNode(deep: bool) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn CreateAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlAttribute> = "CreateAttribute";
            inst fn CreateAttribute_Il2CppString1(qualifiedName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlAttribute> = "CreateAttribute";
            virtual(74) fn CreateAttribute_Il2CppString_Il2CppString2(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlAttribute> = "CreateAttribute";
            virtual(63) fn CreateCDataSection(data: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlCDataSection>;
            virtual(64) fn CreateComment(data: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlComment>;
            virtual(75) fn CreateDefaultAttribute(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlAttribute>;
            virtual(66) fn CreateDocumentFragment() -> __il::Gc<crate::System::Xml::XmlDocumentFragment>;
            virtual(65) fn CreateDocumentType(name: __il::Gc<__il::Il2CppString>, publicId: __il::Gc<__il::Il2CppString>, systemId: __il::Gc<__il::Il2CppString>, internalSubset: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlDocumentType>;
            inst fn CreateElement_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlElement> = "CreateElement";
            inst fn CreateElement_Il2CppString1(qualifiedName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlElement> = "CreateElement";
            virtual(76) fn CreateElement_Il2CppString_Il2CppString2(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlElement> = "CreateElement";
            virtual(67) fn CreateEntityReference(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlEntityReference>;
            virtual(6) fn CreateNavigator_0() -> __il::Gc<crate::System::Xml::XPath::XPathNavigator> = "CreateNavigator";
            virtual(72) fn CreateNavigator_XmlNode1(node: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XPath::XPathNavigator> = "CreateNavigator";
            virtual(68) fn CreateProcessingInstruction(target: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlProcessingInstruction>;
            virtual(71) fn CreateSignificantWhitespace(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlSignificantWhitespace>;
            virtual(70) fn CreateTextNode(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlText>;
            virtual(73) fn CreateWhitespace(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlWhitespace>;
            virtual(69) fn CreateXmlDeclaration(version: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<__il::Il2CppString>, standalone: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlDeclaration>;
            inst fn GetDefaultAttribute(elem: __il::Gc<crate::System::Xml::XmlElement>, attrPrefix: __il::Gc<__il::Il2CppString>, attrLocalname: __il::Gc<__il::Il2CppString>, attrNamespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlAttribute>;
            inst fn GetElement(elementList: __il::Gc<crate::System::Collections::ArrayList>, elem: __il::Gc<crate::System::Xml::XmlElement>) -> __il::Gc<crate::System::WeakReference>;
            inst fn GetEntityNode(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlEntity>;
            virtual(51) fn GetEventArgs(node: __il::Gc<crate::System::Xml::XmlNode>, oldParent: __il::Gc<crate::System::Xml::XmlNode>, newParent: __il::Gc<crate::System::Xml::XmlNode>, oldValue: __il::Gc<__il::Il2CppString>, newValue: __il::Gc<__il::Il2CppString>, action: crate::System::Xml::XmlNodeChangedAction) -> __il::Gc<crate::System::Xml::XmlNodeChangedEventArgs>;
            inst fn GetIDInfoByElement(eleName: __il::Gc<crate::System::Xml::XmlName>) -> __il::Gc<crate::System::Xml::XmlName>;
            inst fn GetIDInfoByElement_(eleName: __il::Gc<crate::System::Xml::XmlName>) -> __il::Gc<crate::System::Xml::XmlName>;
            inst fn GetInsertEventArgsForLoad(node: __il::Gc<crate::System::Xml::XmlNode>, newParent: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNodeChangedEventArgs>;
            inst fn GetResolver() -> __il::Gc<crate::System::Xml::XmlResolver>;
            inst fn GetSchemaElementDecl(elem: __il::Gc<crate::System::Xml::XmlElement>) -> __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>;
            inst fn GetXmlName(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>, schemaInfo: __il::Gc<crate::System::Xml::Schema::IXmlSchemaInfo>) -> __il::Gc<crate::System::Xml::XmlName>;
            inst fn HasNodeTypeInNextSiblings(nt: crate::System::Xml::XmlNodeType, refNode: __il::Gc<crate::System::Xml::XmlNode>) -> bool;
            inst fn HasNodeTypeInPrevSiblings(nt: crate::System::Xml::XmlNodeType, refNode: __il::Gc<crate::System::Xml::XmlNode>) -> bool;
            inst fn ImportAttributes(fromElem: __il::Gc<crate::System::Xml::XmlNode>, toElem: __il::Gc<crate::System::Xml::XmlNode>);
            inst fn ImportChildren(fromNode: __il::Gc<crate::System::Xml::XmlNode>, toNode: __il::Gc<crate::System::Xml::XmlNode>, deep: bool);
            inst fn ImportNodeInternal(node: __il::Gc<crate::System::Xml::XmlNode>, deep: bool) -> __il::Gc<crate::System::Xml::XmlNode>;
            static fn IsTextNode(nt: crate::System::Xml::XmlNodeType) -> bool;
            virtual(28) fn IsValidChildType(_cordl_type: crate::System::Xml::XmlNodeType) -> bool;
            virtual(78) fn Load(reader: __il::Gc<crate::System::Xml::XmlReader>);
            virtual(79) fn LoadXml(xml: __il::Gc<__il::Il2CppString>);
            ctor fn New_0();
            ctor fn New_XmlImplementation2(imp: __il::Gc<crate::System::Xml::XmlImplementation>);
            ctor fn New_XmlNameTable1(nt: __il::Gc<crate::System::Xml::XmlNameTable>);
            inst fn NormalizeText(n: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn PrepareDefaultAttribute(attdef: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>, attrPrefix: __il::Gc<__il::Il2CppString>, attrLocalname: __il::Gc<__il::Il2CppString>, attrNamespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlAttribute>;
            virtual(77) fn ReadNode(reader: __il::Gc<crate::System::Xml::XmlReader>) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn RemoveElementWithId(id: __il::Gc<__il::Il2CppString>, elem: __il::Gc<crate::System::Xml::XmlElement>);
            virtual(80) fn Save(w: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn SetBaseURI(inBaseURI: __il::Gc<__il::Il2CppString>);
            inst fn SetDefaultNamespace(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            inst fn SetupReader(tr: __il::Gc<crate::System::Xml::XmlTextReader>) -> __il::Gc<crate::System::Xml::XmlTextReader>;
            virtual(45) fn WriteContentTo(xw: __il::Gc<crate::System::Xml::XmlWriter>);
            virtual(44) fn WriteTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_XmlImplementation2(imp: __il::Gc<crate::System::Xml::XmlImplementation>) = ".ctor";
            inst fn _ctor_XmlNameTable1(nt: __il::Gc<crate::System::Xml::XmlNameTable>) = ".ctor";
            inst fn get_ActualLoadingStatus() -> bool;
            virtual(43) fn get_BaseURI() -> __il::Gc<__il::Il2CppString>;
            inst fn get_CanReportValidity() -> bool;
            virtual(61) fn get_Declaration() -> __il::Gc<crate::System::Xml::XmlDeclaration>;
            inst fn get_DocumentElement() -> __il::Gc<crate::System::Xml::XmlElement>;
            virtual(60) fn get_DocumentType() -> __il::Gc<crate::System::Xml::XmlDocumentType>;
            inst fn get_DtdSchemaInfo() -> __il::Gc<crate::System::Xml::Schema::SchemaInfo>;
            inst fn get_Encoding() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Entities() -> __il::Gc<crate::System::Xml::XmlNamedNodeMap>;
            inst fn get_HasEntityReferences() -> bool;
            inst fn get_HasSetResolver() -> bool;
            inst fn get_Implementation() -> __il::Gc<crate::System::Xml::XmlImplementation>;
            virtual(19) fn get_IsContainer() -> bool;
            inst fn get_IsLoading() -> bool;
            virtual(38) fn get_IsReadOnly() -> bool;
            virtual(20) fn get_LastNode() -> __il::Gc<crate::System::Xml::XmlLinkedNode>;
            virtual(37) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
            inst fn get_NamespaceXml() -> __il::Gc<crate::System::Xml::XmlAttribute>;
            virtual(10) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            virtual(16) fn get_OwnerDocument() -> __il::Gc<crate::System::Xml::XmlDocument>;
            virtual(11) fn get_ParentNode() -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(42) fn get_SchemaInfo() -> __il::Gc<crate::System::Xml::Schema::IXmlSchemaInfo>;
            inst fn get_Standalone() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Version() -> __il::Gc<__il::Il2CppString>;
            virtual(56) fn get_XPNodeType() -> crate::System::Xml::XPath::XPathNodeType;
            inst fn set_DtdSchemaInfo(value: __il::Gc<crate::System::Xml::Schema::SchemaInfo>);
            inst fn set_Entities(value: __il::Gc<crate::System::Xml::XmlNamedNodeMap>);
            virtual(40) fn set_InnerText(value: __il::Gc<__il::Il2CppString>);
            virtual(41) fn set_InnerXml(value: __il::Gc<__il::Il2CppString>);
            inst fn set_IsLoading(value: bool);
            virtual(21) fn set_LastNode(value: __il::Gc<crate::System::Xml::XmlLinkedNode>);
            inst fn set_Schemas(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>);
            virtual(62) fn set_XmlResolver(value: __il::Gc<crate::System::Xml::XmlResolver>);
        }
    }
}
