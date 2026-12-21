use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaValidator")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaValidator", feature = "System+Xml+Schema+XmlSchemaValidator")]
    class XmlSchemaValidator: __il::Il2CppObject {
        fields {
            pub schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>,
            pub validationFlags: crate::System::Xml::Schema::XmlSchemaValidationFlags,
            pub startIDConstraint: i32,
            pub isRoot: bool,
            pub rootHasSchema: bool,
            pub attrValid: bool,
            pub checkEntity: bool,
            pub compiledSchemaInfo: __il::Gc<crate::System::Xml::Schema::SchemaInfo>,
            pub dtdSchemaInfo: __il::Gc<crate::System::Xml::IDtdInfo>,
            pub validatedNamespaces: __il::Gc<crate::System::Collections::Hashtable>,
            pub validationStack: __il::Gc<crate::System::Xml::HWStack>,
            pub context: __il::Gc<crate::System::Xml::Schema::ValidationState>,
            pub currentState: crate::System::Xml::Schema::ValidatorState,
            pub attPresence: __il::Gc<crate::System::Collections::Hashtable>,
            pub wildID: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>,
            pub IDs: __il::Gc<crate::System::Collections::Hashtable>,
            pub idRefListHead: __il::Gc<crate::System::Xml::Schema::IdRefNode>,
            pub contextQName: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub NsXs: __il::Gc<__il::Il2CppString>,
            pub NsXsi: __il::Gc<__il::Il2CppString>,
            pub NsXmlNs: __il::Gc<__il::Il2CppString>,
            pub NsXml: __il::Gc<__il::Il2CppString>,
            pub partialValidationType: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>,
            pub textValue: __il::Gc<crate::System::Text::StringBuilder>,
            pub eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>,
            pub validationEventSender: __il::Gc<__il::Il2CppObject>,
            pub nameTable: __il::Gc<crate::System::Xml::XmlNameTable>,
            pub positionInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>,
            pub dummyPositionInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>,
            pub xmlResolver: __il::Gc<crate::System::Xml::XmlResolver>,
            pub sourceUri: __il::Gc<crate::System::Uri>,
            pub sourceUriString: __il::Gc<__il::Il2CppString>,
            pub nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>,
            pub processContents: crate::System::Xml::Schema::XmlSchemaContentProcessing,
            pub xsiTypeString: __il::Gc<__il::Il2CppString>,
            pub xsiNilString: __il::Gc<__il::Il2CppString>,
            pub xsiSchemaLocationString: __il::Gc<__il::Il2CppString>,
            pub xsiNoNamespaceSchemaLocationString: __il::Gc<__il::Il2CppString>,
            pub xmlCharType: crate::System::Xml::XmlCharType,
        }
        methods {
            inst fn AddIdentityConstraints();
            inst fn AddSchema(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>);
            inst fn AddXmlNamespaceSchema();
            inst fn AttributeIdentityConstraints(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, obj: __il::Gc<__il::Il2CppObject>, sobj: __il::Gc<__il::Il2CppString>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>);
            static fn BuildElementName_Il2CppString_Il2CppString1(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "BuildElementName";
            static fn BuildElementName_XmlQualifiedName0(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<__il::Il2CppString> = "BuildElementName";
            inst fn CheckAttributeValue(value: __il::Gc<__il::Il2CppObject>, attdef: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>) -> __il::Gc<__il::Il2CppObject>;
            inst fn CheckElementProperties();
            inst fn CheckElementValue(stringValue: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn CheckForwardRefs();
            inst fn CheckIsXmlAttribute(attQName: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Xml::Schema::SchemaAttDef>;
            inst fn CheckMixedValueConstraint(elementValue: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn CheckRequiredAttributes(currentElementDecl: __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>);
            inst fn CheckStateTransition(toState: crate::System::Xml::Schema::ValidatorState, methodName: __il::Gc<__il::Il2CppString>);
            inst fn CheckTokenizedTypes(dtype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>, typedValue: __il::Gc<__il::Il2CppObject>, attrValue: bool);
            inst fn CheckXsiTypeAndNil(elementDecl: __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>, xsiType: __il::Gc<__il::Il2CppString>, xsiNil: __il::Gc<__il::Il2CppString>, declFound: __il::ByRefMut<bool>) -> __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>;
            inst fn ClearPSVI();
            static fn CompleteValidationError(context: __il::Gc<crate::System::Xml::Schema::ValidationState>, eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>, sender: __il::Gc<__il::Il2CppObject>, sourceUri: __il::Gc<__il::Il2CppString>, lineNo: i32, linePos: i32, schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>);
            inst fn ElementIdentityConstraints();
            static fn ElementValidationError(name: __il::Gc<crate::System::Xml::XmlQualifiedName>, context: __il::Gc<crate::System::Xml::Schema::ValidationState>, eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>, sender: __il::Gc<__il::Il2CppObject>, sourceUri: __il::Gc<__il::Il2CppString>, lineNo: i32, linePos: i32, schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>);
            inst fn EndElementIdentityConstraints(typedValue: __il::Gc<__il::Il2CppObject>, stringValue: __il::Gc<__il::Il2CppString>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>);
            inst fn EndValidation();
            static fn EnumerateAny(builder: __il::Gc<crate::System::Text::StringBuilder>, namespaces: __il::Gc<__il::Il2CppString>);
            inst fn FastGetElementDecl(elementName: __il::Gc<crate::System::Xml::XmlQualifiedName>, particle: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>;
            inst fn FindId(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetConcatenatedValue() -> __il::Gc<__il::Il2CppString>;
            inst fn GetDefaultAttributePrefix(attributeNS: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetSchemaElement() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>;
            inst fn GetSubstitutionGroupHead(member: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>;
            inst fn GetTypeName(decl: __il::Gc<crate::System::Xml::Schema::SchemaDeclBase>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetUnspecifiedDefaultAttributes(defaultAttributes: __il::Gc<crate::System::Collections::ArrayList>, createNodeData: bool);
            inst fn Init();
            inst fn Initialize_0() = "Initialize";
            inst fn Initialize_XmlSchemaObject1(partialValidationType: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>) = "Initialize";
            inst fn InternalValidateEndElement(schemaInfo: __il::Gc<crate::System::Xml::Schema::XmlSchemaInfo>, typedValue: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn LoadSchema(uri: __il::Gc<__il::Il2CppString>, url: __il::Gc<__il::Il2CppString>);
            ctor fn New(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, schemas: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>, namespaceResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>, validationFlags: crate::System::Xml::Schema::XmlSchemaValidationFlags);
            inst fn Pop();
            static fn PrintExpectedElements(expected: __il::Gc<crate::System::Collections::ArrayList>, getParticles: bool) -> __il::Gc<__il::Il2CppString>;
            static fn PrintNames(expected: __il::Gc<crate::System::Collections::ArrayList>) -> __il::Gc<__il::Il2CppString>;
            static fn PrintNamesWithNS(expected: __il::Gc<crate::System::Collections::ArrayList>, builder: __il::Gc<crate::System::Text::StringBuilder>);
            inst fn ProcessEntity(name: __il::Gc<__il::Il2CppString>);
            inst fn ProcessSchemaLocations(xsiSchemaLocation: __il::Gc<__il::Il2CppString>, xsiNoNamespaceSchemaLocation: __il::Gc<__il::Il2CppString>);
            inst fn ProcessTokenizedType(ttype: crate::System::Xml::XmlTokenizedType, name: __il::Gc<__il::Il2CppString>, attrValue: bool);
            inst fn Push(elementName: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            static fn QNameString(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn RecompileSchemaSet();
            inst fn Reset();
            inst fn SaveTextValue(value: __il::Gc<__il::Il2CppObject>);
            inst fn SendValidationEvent_Il2CppString0(code: __il::Gc<__il::Il2CppString>) = "SendValidationEvent";
            inst fn SendValidationEvent_Il2CppString_Il2CppArray1(code: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = "SendValidationEvent";
            inst fn SendValidationEvent_Il2CppString_Il2CppArray_Exception5(code: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, innerException: __il::Gc<crate::System::Exception>) = "SendValidationEvent";
            inst fn SendValidationEvent_Il2CppString_Il2CppArray_Exception_XmlSeverityType4(code: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, innerException: __il::Gc<crate::System::Exception>, severity: crate::System::Xml::Schema::XmlSeverityType) = "SendValidationEvent";
            inst fn SendValidationEvent_Il2CppString_Il2CppString2(code: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>) = "SendValidationEvent";
            inst fn SendValidationEvent_Il2CppString_Il2CppString_Il2CppString3(code: __il::Gc<__il::Il2CppString>, arg1: __il::Gc<__il::Il2CppString>, arg2: __il::Gc<__il::Il2CppString>) = "SendValidationEvent";
            inst fn SendValidationEvent_Il2CppString_Il2CppString_XmlSeverityType8(code: __il::Gc<__il::Il2CppString>, msg: __il::Gc<__il::Il2CppString>, severity: crate::System::Xml::Schema::XmlSeverityType) = "SendValidationEvent";
            static fn SendValidationEvent_ValidationEventHandler_Il2CppObject_XmlSchemaValidationException_XmlSeverityType10(eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>, sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::Xml::Schema::XmlSchemaValidationException>, severity: crate::System::Xml::Schema::XmlSeverityType) = "SendValidationEvent";
            inst fn SendValidationEvent_XmlSchemaException7(e: __il::Gc<crate::System::Xml::Schema::XmlSchemaException>) = "SendValidationEvent";
            inst fn SendValidationEvent_XmlSchemaValidationException6(e: __il::Gc<crate::System::Xml::Schema::XmlSchemaValidationException>) = "SendValidationEvent";
            inst fn SendValidationEvent_XmlSchemaValidationException_XmlSeverityType9(e: __il::Gc<crate::System::Xml::Schema::XmlSchemaValidationException>, severity: crate::System::Xml::Schema::XmlSeverityType) = "SendValidationEvent";
            inst fn SetDtdSchemaInfo(dtdSchemaInfo: __il::Gc<crate::System::Xml::IDtdInfo>);
            inst fn SkipToEndElement(schemaInfo: __il::Gc<crate::System::Xml::Schema::XmlSchemaInfo>);
            inst fn ThrowDeclNotFoundWarningOrError(declFound: bool);
            inst fn ValidateAtomicValue_Il2CppObject1(parsedValue: __il::Gc<__il::Il2CppObject>, memberType: __il::ByRefMut<__il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>>) -> __il::Gc<__il::Il2CppObject> = "ValidateAtomicValue";
            inst fn ValidateAtomicValue_Il2CppString0(stringValue: __il::Gc<__il::Il2CppString>, memberType: __il::ByRefMut<__il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>>) -> __il::Gc<__il::Il2CppObject> = "ValidateAtomicValue";
            inst fn ValidateAttribute_Il2CppString_XmlSchemaInfo1(lName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, attributeValueGetter: __il::Gc<crate::System::Xml::Schema::XmlValueGetter>, attributeStringValue: __il::Gc<__il::Il2CppString>, schemaInfo: __il::Gc<crate::System::Xml::Schema::XmlSchemaInfo>) -> __il::Gc<__il::Il2CppObject> = "ValidateAttribute";
            inst fn ValidateAttribute_XmlSchemaInfo0(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, attributeValue: __il::Gc<crate::System::Xml::Schema::XmlValueGetter>, schemaInfo: __il::Gc<crate::System::Xml::Schema::XmlSchemaInfo>) -> __il::Gc<__il::Il2CppObject> = "ValidateAttribute";
            inst fn ValidateElement(localName: __il::Gc<__il::Il2CppString>, namespaceUri: __il::Gc<__il::Il2CppString>, schemaInfo: __il::Gc<crate::System::Xml::Schema::XmlSchemaInfo>, xsiType: __il::Gc<__il::Il2CppString>, xsiNil: __il::Gc<__il::Il2CppString>, xsiSchemaLocation: __il::Gc<__il::Il2CppString>, xsiNoNamespaceSchemaLocation: __il::Gc<__il::Il2CppString>);
            inst fn ValidateElementContext(elementName: __il::Gc<crate::System::Xml::XmlQualifiedName>, invalidElementInContext: __il::ByRefMut<bool>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ValidateEndElement(schemaInfo: __il::Gc<crate::System::Xml::Schema::XmlSchemaInfo>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ValidateEndOfAttributes(schemaInfo: __il::Gc<crate::System::Xml::Schema::XmlSchemaInfo>);
            inst fn ValidateStartElementIdentityConstraints();
            inst fn ValidateText_Il2CppString_XmlValueGetter1(elementStringValue: __il::Gc<__il::Il2CppString>, elementValueGetter: __il::Gc<crate::System::Xml::Schema::XmlValueGetter>) = "ValidateText";
            inst fn ValidateText_XmlValueGetter0(elementValue: __il::Gc<crate::System::Xml::Schema::XmlValueGetter>) = "ValidateText";
            inst fn ValidateWhitespace_Il2CppString_XmlValueGetter1(elementStringValue: __il::Gc<__il::Il2CppString>, elementValueGetter: __il::Gc<crate::System::Xml::Schema::XmlValueGetter>) = "ValidateWhitespace";
            inst fn ValidateWhitespace_XmlValueGetter0(elementValue: __il::Gc<crate::System::Xml::Schema::XmlValueGetter>) = "ValidateWhitespace";
            inst fn _ctor(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, schemas: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>, namespaceResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>, validationFlags: crate::System::Xml::Schema::XmlSchemaValidationFlags) = ".ctor";
            inst fn add_ValidationEventHandler(value: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>);
            inst fn get_CurrentContentType() -> crate::System::Xml::Schema::XmlSchemaContentType;
            inst fn get_HasIdentityConstraints() -> bool;
            inst fn get_HasSchema() -> bool;
            inst fn get_ProcessIdentityConstraints() -> bool;
            inst fn get_ProcessSchemaHints() -> bool;
            inst fn get_ReportValidationWarnings() -> bool;
            inst fn get_SchemaSet() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>;
            inst fn get_StrictlyAssessed() -> bool;
            inst fn get_ValidationFlags() -> crate::System::Xml::Schema::XmlSchemaValidationFlags;
            inst fn remove_ValidationEventHandler(value: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>);
            inst fn set_LineInfoProvider(value: __il::Gc<crate::System::Xml::IXmlLineInfo>);
            inst fn set_SourceUri(value: __il::Gc<crate::System::Uri>);
            inst fn set_ValidationEventSender(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_XmlResolver(value: __il::Gc<crate::System::Xml::XmlResolver>);
        }
    }
}
