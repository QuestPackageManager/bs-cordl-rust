use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlNodeReaderNavigator")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlNodeReaderNavigator", feature = "System+Xml+XmlNodeReaderNavigator")]
    class XmlNodeReaderNavigator: __il::Il2CppObject {
        fields {
            pub curNode: __il::Gc<crate::System::Xml::XmlNode>,
            pub elemNode: __il::Gc<crate::System::Xml::XmlNode>,
            pub logNode: __il::Gc<crate::System::Xml::XmlNode>,
            pub attrIndex: i32,
            pub logAttrIndex: i32,
            pub nameTable: __il::Gc<crate::System::Xml::XmlNameTable>,
            pub doc: __il::Gc<crate::System::Xml::XmlDocument>,
            pub nAttrInd: i32,
            pub nDeclarationAttrCount: i32,
            pub nDocTypeAttrCount: i32,
            pub nLogLevel: i32,
            pub nLogAttrInd: i32,
            pub bLogOnAttrVal: bool,
            pub bCreatedOnAttribute: bool,
            pub decNodeAttributes: __il::Gc<__il::Il2CppArray<crate::System::Xml::XmlNodeReaderNavigator_VirtualAttribute>>,
            pub docTypeNodeAttributes: __il::Gc<__il::Il2CppArray<crate::System::Xml::XmlNodeReaderNavigator_VirtualAttribute>>,
            pub bOnAttrVal: bool,
        }
        types {
            #[cfg(feature = "System+Xml+XmlNodeReaderNavigator+VirtualAttribute")]
            pub VirtualAttribute = crate::System::Xml::XmlNodeReaderNavigator_VirtualAttribute;
        }
        methods {
            inst fn CheckIndexCondition(attributeIndex: i32);
            inst fn DefaultLookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetAttributeFromElement_Il2CppString1(elem: __il::Gc<crate::System::Xml::XmlElement>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttributeFromElement";
            inst fn GetAttributeFromElement_XmlElement_Il2CppString0(elem: __il::Gc<crate::System::Xml::XmlElement>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttributeFromElement";
            inst fn GetAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            inst fn GetAttribute_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            inst fn GetAttribute_i32_2(attributeIndex: i32) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            inst fn GetDecAttrInd(name: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn GetDeclarationAttr_XmlDeclaration_Il2CppString0(decl: __il::Gc<crate::System::Xml::XmlDeclaration>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetDeclarationAttr";
            inst fn GetDeclarationAttr_i32_1(i: i32) -> __il::Gc<__il::Il2CppString> = "GetDeclarationAttr";
            inst fn GetDocTypeAttrInd(name: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn GetDocumentTypeAttr_XmlDocumentType_Il2CppString0(docType: __il::Gc<crate::System::Xml::XmlDocumentType>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetDocumentTypeAttr";
            inst fn GetDocumentTypeAttr_i32_1(i: i32) -> __il::Gc<__il::Il2CppString> = "GetDocumentTypeAttr";
            inst fn GetNamespacesInScope(scope: crate::System::Xml::XmlNamespaceScope) -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
            inst fn InitDecAttr();
            inst fn InitDocTypeAttr();
            inst fn IsLocalNameEmpty(nt: crate::System::Xml::XmlNodeType) -> bool;
            inst fn LogMove(level: i32);
            inst fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn LookupPrefix(namespaceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn MoveToAttributeFromElement(elem: __il::Gc<crate::System::Xml::XmlElement>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn MoveToAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            inst fn MoveToAttribute_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            inst fn MoveToAttribute_i32_2(attributeIndex: i32) = "MoveToAttribute";
            inst fn MoveToElement() -> bool;
            inst fn MoveToFirstChild() -> bool;
            inst fn MoveToNext() -> bool;
            inst fn MoveToNextAttribute(level: __il::ByRefMut<i32>) -> bool;
            inst fn MoveToNextSibling(node: __il::Gc<crate::System::Xml::XmlNode>) -> bool;
            inst fn MoveToParent() -> bool;
            ctor fn New(node: __il::Gc<crate::System::Xml::XmlNode>);
            inst fn ReadAttributeValue(level: __il::ByRefMut<i32>, bResolveEntity: __il::ByRefMut<bool>, nt: __il::ByRefMut<crate::System::Xml::XmlNodeType>) -> bool;
            inst fn ResetMove(level: __il::ByRefMut<i32>, nt: __il::ByRefMut<crate::System::Xml::XmlNodeType>);
            inst fn ResetToAttribute(level: __il::ByRefMut<i32>);
            inst fn RollBackMove(level: __il::ByRefMut<i32>);
            inst fn _ctor(node: __il::Gc<crate::System::Xml::XmlNode>) = ".ctor";
            inst fn get_AttributeCount() -> i32;
            inst fn get_BaseURI() -> __il::Gc<__il::Il2CppString>;
            inst fn get_CreatedOnAttribute() -> bool;
            inst fn get_Document() -> __il::Gc<crate::System::Xml::XmlDocument>;
            inst fn get_IsDefault() -> bool;
            inst fn get_IsEmptyElement() -> bool;
            inst fn get_IsOnDeclOrDocType() -> bool;
            inst fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
            inst fn get_NamespaceURI() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            inst fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SchemaInfo() -> __il::Gc<crate::System::Xml::Schema::IXmlSchemaInfo>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn get_XmlLang() -> __il::Gc<__il::Il2CppString>;
            inst fn get_XmlSpace() -> crate::System::Xml::XmlSpace;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlNodeReaderNavigator+VirtualAttribute")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlNodeReaderNavigator/VirtualAttribute", feature = "System+Xml+XmlNodeReaderNavigator+VirtualAttribute")]
    struct XmlNodeReaderNavigator_VirtualAttribute {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub value: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
