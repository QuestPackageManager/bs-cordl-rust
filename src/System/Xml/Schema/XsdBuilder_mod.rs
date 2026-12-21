use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XsdBuilder")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XsdBuilder", feature = "System+Xml+Schema+XsdBuilder")]
    class XsdBuilder: crate::System::Xml::Schema::SchemaBuilder {
        fields {
            pub reader: __il::Gc<crate::System::Xml::XmlReader>,
            pub positionInfo: __il::Gc<crate::System::Xml::PositionInfo>,
            pub currentEntry: __il::Gc<crate::System::Xml::Schema::XsdBuilder_XsdEntry>,
            pub nextEntry: __il::Gc<crate::System::Xml::Schema::XsdBuilder_XsdEntry>,
            pub hasChild: bool,
            pub stateHistory: __il::Gc<crate::System::Xml::HWStack>,
            pub containerStack: __il::Gc<crate::System::Collections::Stack>,
            pub nameTable: __il::Gc<crate::System::Xml::XmlNameTable>,
            pub schemaNames: __il::Gc<crate::System::Xml::Schema::SchemaNames>,
            pub namespaceManager: __il::Gc<crate::System::Xml::XmlNamespaceManager>,
            pub canIncludeImport: bool,
            pub schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>,
            pub xso: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>,
            pub element: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>,
            pub anyElement: __il::Gc<crate::System::Xml::Schema::XmlSchemaAny>,
            pub attribute: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute>,
            pub anyAttribute: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>,
            pub complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>,
            pub simpleType: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>,
            pub complexContent: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexContent>,
            pub complexContentExtension: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexContentExtension>,
            pub complexContentRestriction: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexContentRestriction>,
            pub simpleContent: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleContent>,
            pub simpleContentExtension: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleContentExtension>,
            pub simpleContentRestriction: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleContentRestriction>,
            pub simpleTypeUnion: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleTypeUnion>,
            pub simpleTypeList: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleTypeList>,
            pub simpleTypeRestriction: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleTypeRestriction>,
            pub group: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroup>,
            pub groupRef: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroupRef>,
            pub all: __il::Gc<crate::System::Xml::Schema::XmlSchemaAll>,
            pub choice: __il::Gc<crate::System::Xml::Schema::XmlSchemaChoice>,
            pub sequence: __il::Gc<crate::System::Xml::Schema::XmlSchemaSequence>,
            pub particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>,
            pub attributeGroup: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttributeGroup>,
            pub attributeGroupRef: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttributeGroupRef>,
            pub notation: __il::Gc<crate::System::Xml::Schema::XmlSchemaNotation>,
            pub identityConstraint: __il::Gc<crate::System::Xml::Schema::XmlSchemaIdentityConstraint>,
            pub xpath: __il::Gc<crate::System::Xml::Schema::XmlSchemaXPath>,
            pub include: __il::Gc<crate::System::Xml::Schema::XmlSchemaInclude>,
            pub import: __il::Gc<crate::System::Xml::Schema::XmlSchemaImport>,
            pub annotation: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotation>,
            pub appInfo: __il::Gc<crate::System::Xml::Schema::XmlSchemaAppInfo>,
            pub documentation: __il::Gc<crate::System::Xml::Schema::XmlSchemaDocumentation>,
            pub facet: __il::Gc<crate::System::Xml::Schema::XmlSchemaFacet>,
            pub markup: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlNode>>>,
            pub redefine: __il::Gc<crate::System::Xml::Schema::XmlSchemaRedefine>,
            pub validationEventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>,
            pub unhandledAttributes: __il::Gc<crate::System::Collections::ArrayList>,
            pub namespaces: __il::Gc<crate::System::Collections::Hashtable>,
        }
        types {
            #[cfg(feature = "System+Xml+Schema+XsdBuilder+BuilderNamespaceManager")]
            pub BuilderNamespaceManager = crate::System::Xml::Schema::XsdBuilder_BuilderNamespaceManager;
            #[cfg(feature = "System+Xml+Schema+XsdBuilder+State")]
            pub State = crate::System::Xml::Schema::XsdBuilder_State;
            #[cfg(feature = "System+Xml+Schema+XsdBuilder+XsdAttributeEntry")]
            pub XsdAttributeEntry = crate::System::Xml::Schema::XsdBuilder_XsdAttributeEntry;
            #[cfg(feature = "System+Xml+Schema+XsdBuilder+XsdBuildFunction")]
            pub XsdBuildFunction = crate::System::Xml::Schema::XsdBuilder_XsdBuildFunction;
            #[cfg(feature = "System+Xml+Schema+XsdBuilder+XsdEndChildFunction")]
            pub XsdEndChildFunction = crate::System::Xml::Schema::XsdBuilder_XsdEndChildFunction;
            #[cfg(feature = "System+Xml+Schema+XsdBuilder+XsdEntry")]
            pub XsdEntry = crate::System::Xml::Schema::XsdBuilder_XsdEntry;
            #[cfg(feature = "System+Xml+Schema+XsdBuilder+XsdInitFunction")]
            pub XsdInitFunction = crate::System::Xml::Schema::XsdBuilder_XsdInitFunction;
        }
        methods {
            inst fn AddAttribute(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            inst fn AddParticle(particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>);
            static fn BuildAnnotated_Id(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildAnyAttribute_Namespace(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildAnyAttribute_ProcessContents(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildAny_Namespace(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildAny_ProcessContents(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildAppinfo_Source(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildAttributeGroupRef_Ref(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildAttributeGroup_Name(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildAttribute_Default(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildAttribute_Fixed(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildAttribute_Form(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildAttribute_Name(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildAttribute_Ref(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildAttribute_Type(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildAttribute_Use(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildComplexContentExtension_Base(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildComplexContentRestriction_Base(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildComplexContent_Mixed(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildComplexType_Abstract(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildComplexType_Block(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildComplexType_Final(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildComplexType_Mixed(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildComplexType_Name(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildDocumentation_Source(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildDocumentation_XmlLang(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildElement_Abstract(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildElement_Block(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildElement_Default(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildElement_Final(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildElement_Fixed(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildElement_Form(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildElement_MaxOccurs(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildElement_MinOccurs(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildElement_Name(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildElement_Nillable(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildElement_Ref(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildElement_SubstitutionGroup(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildElement_Type(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildFacet_Fixed(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildFacet_Value(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildField_XPath(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildGroupRef_Ref(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildGroup_Name(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildIdentityConstraint_Name(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildIdentityConstraint_Refer(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildImport_Namespace(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildImport_SchemaLocation(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildInclude_SchemaLocation(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildNotation_Name(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildNotation_Public(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildNotation_System(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildParticle_MaxOccurs(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildParticle_MinOccurs(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildRedefine_SchemaLocation(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildSchema_AttributeFormDefault(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildSchema_BlockDefault(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildSchema_ElementFormDefault(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildSchema_FinalDefault(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildSchema_TargetNamespace(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildSchema_Version(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildSelector_XPath(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildSimpleContentExtension_Base(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildSimpleContentRestriction_Base(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildSimpleTypeList_ItemType(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildSimpleTypeRestriction_Base(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildSimpleTypeUnion_MemberTypes(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildSimpleType_Final(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn BuildSimpleType_Name(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn EndAppinfo(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>);
            virtual(10) fn EndChildren();
            static fn EndDocumentation(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>);
            static fn EndRedefine(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>);
            inst fn GetContainer(state: crate::System::Xml::Schema::XsdBuilder_State) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>;
            inst fn GetNextState(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> bool;
            static fn InitAll(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitAnnotation(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitAny(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitAnyAttribute(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitAppinfo(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitAttribute(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitAttributeGroup(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitAttributeGroupRef(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitChoice(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitComplexContent(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitComplexContentExtension(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitComplexContentRestriction(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitComplexType(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitDocumentation(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitElement(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitFacet(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitField(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitGroup(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitGroupRef(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitIdentityConstraint(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitImport(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitInclude(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitNotation(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitRedefine(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitSchema(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitSelector(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitSequence(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitSimpleContent(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitSimpleContentExtension(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitSimpleContentRestriction(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitSimpleType(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitSimpleTypeList(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitSimpleTypeRestriction(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            static fn InitSimpleTypeUnion(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            virtual(6) fn IsContentParsed() -> bool;
            inst fn IsSkipableElement(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> bool;
            ctor fn New(reader: __il::Gc<crate::System::Xml::XmlReader>, curmgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>, schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, schemaNames: __il::Gc<crate::System::Xml::Schema::SchemaNames>, eventhandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>);
            inst fn ParseBlockFinalEnum(value: __il::Gc<__il::Il2CppString>, attributeName: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn ParseBoolean(value: __il::Gc<__il::Il2CppString>, attributeName: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn ParseEnum(value: __il::Gc<__il::Il2CppString>, attributeName: __il::Gc<__il::Il2CppString>, values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> i32;
            inst fn ParseQName(value: __il::Gc<__il::Il2CppString>, attributeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            static fn ParseUriReference(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn Pop();
            virtual(5) fn ProcessAttribute(prefix: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            virtual(8) fn ProcessCData(value: __il::Gc<__il::Il2CppString>);
            virtual(4) fn ProcessElement(prefix: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(7) fn ProcessMarkup(markup: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlNode>>>);
            inst fn Push();
            inst fn RecordPosition();
            inst fn SendValidationEvent_Il2CppString_Il2CppArray_XmlSeverityType2(code: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, severity: crate::System::Xml::Schema::XmlSeverityType) = "SendValidationEvent";
            inst fn SendValidationEvent_Il2CppString_Il2CppString1(code: __il::Gc<__il::Il2CppString>, msg: __il::Gc<__il::Il2CppString>) = "SendValidationEvent";
            inst fn SendValidationEvent_Il2CppString_Il2CppString_Il2CppString_Il2CppString0(code: __il::Gc<__il::Il2CppString>, arg0: __il::Gc<__il::Il2CppString>, arg1: __il::Gc<__il::Il2CppString>, arg2: __il::Gc<__il::Il2CppString>) = "SendValidationEvent";
            inst fn SendValidationEvent_XmlSchemaException4(e: __il::Gc<crate::System::Xml::Schema::XmlSchemaException>) = "SendValidationEvent";
            inst fn SendValidationEvent_XmlSchemaException_XmlSeverityType3(e: __il::Gc<crate::System::Xml::Schema::XmlSchemaException>, severity: crate::System::Xml::Schema::XmlSeverityType) = "SendValidationEvent";
            inst fn SetContainer(state: crate::System::Xml::Schema::XsdBuilder_State, container: __il::Gc<__il::Il2CppObject>);
            inst fn SetMaxOccurs(particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>, value: __il::Gc<__il::Il2CppString>);
            inst fn SetMinOccurs(particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>, value: __il::Gc<__il::Il2CppString>);
            virtual(9) fn StartChildren();
            inst fn _ctor(reader: __il::Gc<crate::System::Xml::XmlReader>, curmgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>, schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, schemaNames: __il::Gc<crate::System::Xml::Schema::SchemaNames>, eventhandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>) = ".ctor";
            inst fn get_CurrentElement() -> crate::System::Xml::Schema::SchemaNames_Token;
            inst fn get_ParentContainer() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>;
            inst fn get_ParentElement() -> crate::System::Xml::Schema::SchemaNames_Token;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XsdBuilder+BuilderNamespaceManager")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XsdBuilder/BuilderNamespaceManager", feature = "System+Xml+Schema+XsdBuilder+BuilderNamespaceManager")]
    class XsdBuilder_BuilderNamespaceManager: crate::System::Xml::XmlNamespaceManager {
        fields {
            pub nsMgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>,
            pub reader: __il::Gc<crate::System::Xml::XmlReader>,
        }
        methods {
            virtual(16) fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(nsMgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>, reader: __il::Gc<crate::System::Xml::XmlReader>);
            inst fn _ctor(nsMgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>, reader: __il::Gc<crate::System::Xml::XmlReader>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XsdBuilder+State")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XsdBuilder/State")]
    enum XsdBuilder_State: i32 {
        All = 12i32,
        Annotation = 2i32,
        Any = 15i32,
        AnyAttribute = 9i32,
        AppInfo = 45i32,
        Attribute = 6i32,
        AttributeGroup = 7i32,
        AttributeGroupRef = 8i32,
        Choice = 13i32,
        ComplexContent = 19i32,
        ComplexContentExtension = 21i32,
        ComplexContentRestriction = 20i32,
        ComplexType = 18i32,
        Documentation = 46i32,
        Element = 5i32,
        Enumeration = 42i32,
        Field = 32i32,
        FractionDigits = 38i32,
        Group = 10i32,
        GroupRef = 11i32,
        Import = 4i32,
        Include = 3i32,
        Key = 29i32,
        KeyRef = 30i32,
        Length = 39i32,
        MaxExclusive = 35i32,
        MaxInclusive = 36i32,
        MaxLength = 41i32,
        MinExclusive = 33i32,
        MinInclusive = 34i32,
        MinLength = 40i32,
        Notation = 16i32,
        Pattern = 43i32,
        Redefine = 47i32,
        Root = 0i32,
        Schema = 1i32,
        Selector = 31i32,
        Sequence = 14i32,
        SimpleContent = 22i32,
        SimpleContentExtension = 23i32,
        SimpleContentRestriction = 24i32,
        SimpleType = 17i32,
        SimpleTypeList = 26i32,
        SimpleTypeRestriction = 27i32,
        SimpleTypeUnion = 25i32,
        TotalDigits = 37i32,
        Unique = 28i32,
        WhiteSpace = 44i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XsdBuilder+XsdAttributeEntry")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XsdBuilder/XsdAttributeEntry", feature = "System+Xml+Schema+XsdBuilder+XsdAttributeEntry")]
    class XsdBuilder_XsdAttributeEntry: __il::Il2CppObject {
        fields {
            pub Attribute: crate::System::Xml::Schema::SchemaNames_Token,
            pub BuildFunc: __il::Gc<crate::System::Xml::Schema::XsdBuilder_XsdBuildFunction>,
        }
        methods {
            ctor fn New(a: crate::System::Xml::Schema::SchemaNames_Token, build: __il::Gc<crate::System::Xml::Schema::XsdBuilder_XsdBuildFunction>);
            inst fn _ctor(a: crate::System::Xml::Schema::SchemaNames_Token, build: __il::Gc<crate::System::Xml::Schema::XsdBuilder_XsdBuildFunction>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XsdBuilder+XsdBuildFunction")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XsdBuilder/XsdBuildFunction", feature = "System+Xml+Schema+XsdBuilder+XsdBuildFunction")]
    class XsdBuilder_XsdBuildFunction: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XsdBuilder+XsdEndChildFunction")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XsdBuilder/XsdEndChildFunction", feature = "System+Xml+Schema+XsdBuilder+XsdEndChildFunction")]
    class XsdBuilder_XsdEndChildFunction: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XsdBuilder+XsdEntry")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XsdBuilder/XsdEntry", feature = "System+Xml+Schema+XsdBuilder+XsdEntry")]
    class XsdBuilder_XsdEntry: __il::Il2CppObject {
        fields {
            pub Name: crate::System::Xml::Schema::SchemaNames_Token,
            pub CurrentState: crate::System::Xml::Schema::XsdBuilder_State,
            pub NextStates: __il::Gc<__il::Il2CppArray<crate::System::Xml::Schema::XsdBuilder_State>>,
            pub Attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::XsdBuilder_XsdAttributeEntry>>>,
            pub InitFunc: __il::Gc<crate::System::Xml::Schema::XsdBuilder_XsdInitFunction>,
            pub EndChildFunc: __il::Gc<crate::System::Xml::Schema::XsdBuilder_XsdEndChildFunction>,
            pub ParseContent: bool,
        }
        methods {
            ctor fn New(n: crate::System::Xml::Schema::SchemaNames_Token, state: crate::System::Xml::Schema::XsdBuilder_State, nextStates: __il::Gc<__il::Il2CppArray<crate::System::Xml::Schema::XsdBuilder_State>>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::XsdBuilder_XsdAttributeEntry>>>, init: __il::Gc<crate::System::Xml::Schema::XsdBuilder_XsdInitFunction>, end: __il::Gc<crate::System::Xml::Schema::XsdBuilder_XsdEndChildFunction>, parseContent: bool);
            inst fn _ctor(n: crate::System::Xml::Schema::SchemaNames_Token, state: crate::System::Xml::Schema::XsdBuilder_State, nextStates: __il::Gc<__il::Il2CppArray<crate::System::Xml::Schema::XsdBuilder_State>>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::XsdBuilder_XsdAttributeEntry>>>, init: __il::Gc<crate::System::Xml::Schema::XsdBuilder_XsdInitFunction>, end: __il::Gc<crate::System::Xml::Schema::XsdBuilder_XsdEndChildFunction>, parseContent: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XsdBuilder+XsdInitFunction")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XsdBuilder/XsdInitFunction", feature = "System+Xml+Schema+XsdBuilder+XsdInitFunction")]
    class XsdBuilder_XsdInitFunction: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(builder: __il::Gc<crate::System::Xml::Schema::XsdBuilder>, value: __il::Gc<__il::Il2CppString>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
