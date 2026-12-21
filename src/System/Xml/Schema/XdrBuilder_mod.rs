use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XdrBuilder")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XdrBuilder", feature = "System+Xml+Schema+XdrBuilder")]
    class XdrBuilder: crate::System::Xml::Schema::SchemaBuilder {
        fields {
            pub _SchemaInfo: __il::Gc<crate::System::Xml::Schema::SchemaInfo>,
            pub _TargetNamespace: __il::Gc<__il::Il2CppString>,
            pub _reader: __il::Gc<crate::System::Xml::XmlReader>,
            pub positionInfo: __il::Gc<crate::System::Xml::PositionInfo>,
            pub _contentValidator: __il::Gc<crate::System::Xml::Schema::ParticleContentValidator>,
            pub _CurState: __il::Gc<crate::System::Xml::Schema::XdrBuilder_XdrEntry>,
            pub _NextState: __il::Gc<crate::System::Xml::Schema::XdrBuilder_XdrEntry>,
            pub _StateHistory: __il::Gc<crate::System::Xml::HWStack>,
            pub _GroupStack: __il::Gc<crate::System::Xml::HWStack>,
            pub _XdrName: __il::Gc<__il::Il2CppString>,
            pub _XdrPrefix: __il::Gc<__il::Il2CppString>,
            pub _ElementDef: __il::Gc<crate::System::Xml::Schema::XdrBuilder_ElementContent>,
            pub _GroupDef: __il::Gc<crate::System::Xml::Schema::XdrBuilder_GroupContent>,
            pub _AttributeDef: __il::Gc<crate::System::Xml::Schema::XdrBuilder_AttributeContent>,
            pub _UndefinedAttributeTypes: __il::Gc<crate::System::Xml::Schema::XdrBuilder_DeclBaseInfo>,
            pub _BaseDecl: __il::Gc<crate::System::Xml::Schema::XdrBuilder_DeclBaseInfo>,
            pub _NameTable: __il::Gc<crate::System::Xml::XmlNameTable>,
            pub _SchemaNames: __il::Gc<crate::System::Xml::Schema::SchemaNames>,
            pub _CurNsMgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>,
            pub _Text: __il::Gc<__il::Il2CppString>,
            pub validationEventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>,
            pub _UndeclaredElements: __il::Gc<crate::System::Collections::Hashtable>,
            pub xmlResolver: __il::Gc<crate::System::Xml::XmlResolver>,
        }
        types {
            #[cfg(feature = "System+Xml+Schema+XdrBuilder+AttributeContent")]
            pub AttributeContent = crate::System::Xml::Schema::XdrBuilder_AttributeContent;
            #[cfg(feature = "System+Xml+Schema+XdrBuilder+DeclBaseInfo")]
            pub DeclBaseInfo = crate::System::Xml::Schema::XdrBuilder_DeclBaseInfo;
            #[cfg(feature = "System+Xml+Schema+XdrBuilder+ElementContent")]
            pub ElementContent = crate::System::Xml::Schema::XdrBuilder_ElementContent;
            #[cfg(feature = "System+Xml+Schema+XdrBuilder+GroupContent")]
            pub GroupContent = crate::System::Xml::Schema::XdrBuilder_GroupContent;
            #[cfg(feature = "System+Xml+Schema+XdrBuilder+XdrAttributeEntry")]
            pub XdrAttributeEntry = crate::System::Xml::Schema::XdrBuilder_XdrAttributeEntry;
            #[cfg(feature = "System+Xml+Schema+XdrBuilder+XdrBeginChildFunction")]
            pub XdrBeginChildFunction = crate::System::Xml::Schema::XdrBuilder_XdrBeginChildFunction;
            #[cfg(feature = "System+Xml+Schema+XdrBuilder+XdrBuildFunction")]
            pub XdrBuildFunction = crate::System::Xml::Schema::XdrBuilder_XdrBuildFunction;
            #[cfg(feature = "System+Xml+Schema+XdrBuilder+XdrEndChildFunction")]
            pub XdrEndChildFunction = crate::System::Xml::Schema::XdrBuilder_XdrEndChildFunction;
            #[cfg(feature = "System+Xml+Schema+XdrBuilder+XdrEntry")]
            pub XdrEntry = crate::System::Xml::Schema::XdrBuilder_XdrEntry;
            #[cfg(feature = "System+Xml+Schema+XdrBuilder+XdrInitFunction")]
            pub XdrInitFunction = crate::System::Xml::Schema::XdrBuilder_XdrInitFunction;
        }
        methods {
            inst fn AddOrder();
            inst fn CheckDatatype(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>;
            inst fn CheckDefaultAttValue(attDef: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>);
            static fn CompareMinMaxLength(cMin: u32, cMax: u32, builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>);
            virtual(10) fn EndChildren();
            inst fn GetContent(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> i32;
            inst fn GetModel(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> bool;
            inst fn GetNextState(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> bool;
            inst fn GetOrder(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> i32;
            static fn HandleMinMax(pContent: __il::Gc<crate::System::Xml::Schema::ParticleContentValidator>, cMin: u32, cMax: u32);
            virtual(6) fn IsContentParsed() -> bool;
            inst fn IsGlobal(flags: i32) -> bool;
            inst fn IsSkipableAttribute(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> bool;
            inst fn IsSkipableElement(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> bool;
            static fn IsXdrSchema(uri: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsYes(obj: __il::Gc<__il::Il2CppObject>, builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>) -> bool;
            inst fn LoadSchema(uri: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(reader: __il::Gc<crate::System::Xml::XmlReader>, curmgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>, sinfo: __il::Gc<crate::System::Xml::Schema::SchemaInfo>, targetNamspace: __il::Gc<__il::Il2CppString>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, schemaNames: __il::Gc<crate::System::Xml::Schema::SchemaNames>, eventhandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>);
            static fn ParseDtMaxLength(cVal: __il::ByRefMut<u32>, obj: __il::Gc<__il::Il2CppObject>, builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>);
            static fn ParseDtMinLength(cVal: __il::ByRefMut<u32>, obj: __il::Gc<__il::Il2CppObject>, builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>);
            static fn ParseInteger(str: __il::Gc<__il::Il2CppString>, n: __il::ByRefMut<u32>) -> bool;
            static fn ParseMaxOccurs(obj: __il::Gc<__il::Il2CppObject>, builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>) -> u32;
            static fn ParseMinOccurs(obj: __il::Gc<__il::Il2CppObject>, builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>) -> u32;
            inst fn Pop();
            inst fn PopGroupInfo();
            virtual(5) fn ProcessAttribute(prefix: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            virtual(8) fn ProcessCData(value: __il::Gc<__il::Il2CppString>);
            virtual(4) fn ProcessElement(prefix: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(7) fn ProcessMarkup(markup: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlNode>>>);
            inst fn Push();
            inst fn PushGroupInfo();
            inst fn SendValidationEvent_Il2CppString1(code: __il::Gc<__il::Il2CppString>) = "SendValidationEvent";
            inst fn SendValidationEvent_Il2CppString_Il2CppArray_XmlSeverityType0(code: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, severity: crate::System::Xml::Schema::XmlSeverityType) = "SendValidationEvent";
            inst fn SendValidationEvent_Il2CppString_Il2CppString2(code: __il::Gc<__il::Il2CppString>, msg: __il::Gc<__il::Il2CppString>) = "SendValidationEvent";
            inst fn SendValidationEvent_XmlSchemaException_XmlSeverityType3(e: __il::Gc<crate::System::Xml::Schema::XmlSchemaException>, severity: crate::System::Xml::Schema::XmlSeverityType) = "SendValidationEvent";
            inst fn SetAttributePresence(pAttdef: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>, fRequired: bool);
            virtual(9) fn StartChildren();
            static fn XDR_BeginAttribute(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>);
            static fn XDR_BeginAttributeType(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>);
            static fn XDR_BeginElementType(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>);
            static fn XDR_BeginRoot(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>);
            static fn XDR_BuildAttributeType_Default(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildAttributeType_DtMaxLength(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildAttributeType_DtMinLength(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildAttributeType_DtType(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildAttributeType_DtValues(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildAttributeType_Name(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildAttributeType_Required(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildAttribute_Default(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildAttribute_Required(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildAttribute_Type(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildElementType_Content(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildElementType_DtMaxLength(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildElementType_DtMinLength(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildElementType_DtType(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildElementType_DtValues(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildElementType_Model(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildElementType_Name(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildElementType_Order(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildElement_MaxOccurs(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildElement_MinOccurs(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildElement_Type(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildGroup_MaxOccurs(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildGroup_MinOccurs(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildGroup_Order(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildRoot_ID(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            static fn XDR_BuildRoot_Name(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            inst fn XDR_CheckAttributeDefault(decl: __il::Gc<crate::System::Xml::Schema::XdrBuilder_DeclBaseInfo>, pAttdef: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>);
            static fn XDR_EndAttribute(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>);
            static fn XDR_EndAttributeDtType(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>);
            static fn XDR_EndAttributeType(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>);
            static fn XDR_EndElement(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>);
            static fn XDR_EndElementDtType(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>);
            static fn XDR_EndElementType(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>);
            static fn XDR_EndGroup(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>);
            static fn XDR_EndRoot(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>);
            static fn XDR_InitAttribute(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>);
            static fn XDR_InitAttributeDtType(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>);
            static fn XDR_InitAttributeType(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>);
            static fn XDR_InitElement(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>);
            static fn XDR_InitElementDtType(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>);
            static fn XDR_InitElementType(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>);
            static fn XDR_InitGroup(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>);
            static fn XDR_InitRoot(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(reader: __il::Gc<crate::System::Xml::XmlReader>, curmgr: __il::Gc<crate::System::Xml::XmlNamespaceManager>, sinfo: __il::Gc<crate::System::Xml::Schema::SchemaInfo>, targetNamspace: __il::Gc<__il::Il2CppString>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, schemaNames: __il::Gc<crate::System::Xml::Schema::SchemaNames>, eventhandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>) = ".ctor";
            inst fn set_XmlResolver(value: __il::Gc<crate::System::Xml::XmlResolver>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XdrBuilder+AttributeContent")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XdrBuilder/AttributeContent", feature = "System+Xml+Schema+XdrBuilder+AttributeContent")]
    class XdrBuilder_AttributeContent: __il::Il2CppObject {
        fields {
            pub _AttDef: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>,
            pub _Name: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub _Prefix: __il::Gc<__il::Il2CppString>,
            pub _Required: bool,
            pub _MinVal: u32,
            pub _MaxVal: u32,
            pub _MaxLength: u32,
            pub _MinLength: u32,
            pub _EnumerationRequired: bool,
            pub _HasDataType: bool,
            pub _Global: bool,
            pub _Default: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XdrBuilder+DeclBaseInfo")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XdrBuilder/DeclBaseInfo", feature = "System+Xml+Schema+XdrBuilder+DeclBaseInfo")]
    class XdrBuilder_DeclBaseInfo: __il::Il2CppObject {
        fields {
            pub _Name: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub _Prefix: __il::Gc<__il::Il2CppString>,
            pub _TypeName: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub _TypePrefix: __il::Gc<__il::Il2CppString>,
            pub _Default: __il::Gc<__il::Il2CppObject>,
            pub _Revises: __il::Gc<__il::Il2CppObject>,
            pub _MaxOccurs: u32,
            pub _MinOccurs: u32,
            pub _Checking: bool,
            pub _ElementDecl: __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>,
            pub _Attdef: __il::Gc<crate::System::Xml::Schema::SchemaAttDef>,
            pub _Next: __il::Gc<crate::System::Xml::Schema::XdrBuilder_DeclBaseInfo>,
        }
        methods {
            ctor fn New();
            inst fn Reset();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XdrBuilder+ElementContent")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XdrBuilder/ElementContent", feature = "System+Xml+Schema+XdrBuilder+ElementContent")]
    class XdrBuilder_ElementContent: __il::Il2CppObject {
        fields {
            pub _ElementDecl: __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>,
            pub _ContentAttr: i32,
            pub _OrderAttr: i32,
            pub _MasterGroupRequired: bool,
            pub _ExistTerminal: bool,
            pub _AllowDataType: bool,
            pub _HasDataType: bool,
            pub _HasType: bool,
            pub _EnumerationRequired: bool,
            pub _MinVal: u32,
            pub _MaxVal: u32,
            pub _MaxLength: u32,
            pub _MinLength: u32,
            pub _AttDefList: __il::Gc<crate::System::Collections::Hashtable>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XdrBuilder+GroupContent")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XdrBuilder/GroupContent", feature = "System+Xml+Schema+XdrBuilder+GroupContent")]
    class XdrBuilder_GroupContent: __il::Il2CppObject {
        fields {
            pub _MinVal: u32,
            pub _MaxVal: u32,
            pub _HasMaxAttr: bool,
            pub _HasMinAttr: bool,
            pub _Order: i32,
        }
        methods {
            static fn Copy_XdrBuilder_GroupContent0(from: __il::Gc<crate::System::Xml::Schema::XdrBuilder_GroupContent>, to: __il::Gc<crate::System::Xml::Schema::XdrBuilder_GroupContent>) = "Copy";
            static fn Copy_XdrBuilder_GroupContent1(other: __il::Gc<crate::System::Xml::Schema::XdrBuilder_GroupContent>) -> __il::Gc<crate::System::Xml::Schema::XdrBuilder_GroupContent> = "Copy";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XdrBuilder+XdrAttributeEntry")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XdrBuilder/XdrAttributeEntry", feature = "System+Xml+Schema+XdrBuilder+XdrAttributeEntry")]
    class XdrBuilder_XdrAttributeEntry: __il::Il2CppObject {
        fields {
            pub _Attribute: crate::System::Xml::Schema::SchemaNames_Token,
            pub _SchemaFlags: i32,
            pub _Datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>,
            pub _BuildFunc: __il::Gc<crate::System::Xml::Schema::XdrBuilder_XdrBuildFunction>,
        }
        methods {
            ctor fn New_XdrBuilder_XdrBuildFunction0(a: crate::System::Xml::Schema::SchemaNames_Token, ttype: crate::System::Xml::XmlTokenizedType, build: __il::Gc<crate::System::Xml::Schema::XdrBuilder_XdrBuildFunction>);
            ctor fn New_i32_XdrBuilder_XdrBuildFunction1(a: crate::System::Xml::Schema::SchemaNames_Token, ttype: crate::System::Xml::XmlTokenizedType, schemaFlags: i32, build: __il::Gc<crate::System::Xml::Schema::XdrBuilder_XdrBuildFunction>);
            inst fn _ctor_XdrBuilder_XdrBuildFunction0(a: crate::System::Xml::Schema::SchemaNames_Token, ttype: crate::System::Xml::XmlTokenizedType, build: __il::Gc<crate::System::Xml::Schema::XdrBuilder_XdrBuildFunction>) = ".ctor";
            inst fn _ctor_i32_XdrBuilder_XdrBuildFunction1(a: crate::System::Xml::Schema::SchemaNames_Token, ttype: crate::System::Xml::XmlTokenizedType, schemaFlags: i32, build: __il::Gc<crate::System::Xml::Schema::XdrBuilder_XdrBuildFunction>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XdrBuilder+XdrBeginChildFunction")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XdrBuilder/XdrBeginChildFunction", feature = "System+Xml+Schema+XdrBuilder+XdrBeginChildFunction")]
    class XdrBuilder_XdrBeginChildFunction: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XdrBuilder+XdrBuildFunction")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XdrBuilder/XdrBuildFunction", feature = "System+Xml+Schema+XdrBuilder+XdrBuildFunction")]
    class XdrBuilder_XdrBuildFunction: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>, prefix: __il::Gc<__il::Il2CppString>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XdrBuilder+XdrEndChildFunction")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XdrBuilder/XdrEndChildFunction", feature = "System+Xml+Schema+XdrBuilder+XdrEndChildFunction")]
    class XdrBuilder_XdrEndChildFunction: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XdrBuilder+XdrEntry")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XdrBuilder/XdrEntry", feature = "System+Xml+Schema+XdrBuilder+XdrEntry")]
    class XdrBuilder_XdrEntry: __il::Il2CppObject {
        fields {
            pub _Name: crate::System::Xml::Schema::SchemaNames_Token,
            pub _NextStates: __il::Gc<__il::Il2CppArray<i32>>,
            pub _Attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::XdrBuilder_XdrAttributeEntry>>>,
            pub _InitFunc: __il::Gc<crate::System::Xml::Schema::XdrBuilder_XdrInitFunction>,
            pub _BeginChildFunc: __il::Gc<crate::System::Xml::Schema::XdrBuilder_XdrBeginChildFunction>,
            pub _EndChildFunc: __il::Gc<crate::System::Xml::Schema::XdrBuilder_XdrEndChildFunction>,
            pub _AllowText: bool,
        }
        methods {
            ctor fn New(n: crate::System::Xml::Schema::SchemaNames_Token, states: __il::Gc<__il::Il2CppArray<i32>>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::XdrBuilder_XdrAttributeEntry>>>, init: __il::Gc<crate::System::Xml::Schema::XdrBuilder_XdrInitFunction>, begin: __il::Gc<crate::System::Xml::Schema::XdrBuilder_XdrBeginChildFunction>, end: __il::Gc<crate::System::Xml::Schema::XdrBuilder_XdrEndChildFunction>, fText: bool);
            inst fn _ctor(n: crate::System::Xml::Schema::SchemaNames_Token, states: __il::Gc<__il::Il2CppArray<i32>>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::XdrBuilder_XdrAttributeEntry>>>, init: __il::Gc<crate::System::Xml::Schema::XdrBuilder_XdrInitFunction>, begin: __il::Gc<crate::System::Xml::Schema::XdrBuilder_XdrBeginChildFunction>, end: __il::Gc<crate::System::Xml::Schema::XdrBuilder_XdrEndChildFunction>, fText: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XdrBuilder+XdrInitFunction")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XdrBuilder/XdrInitFunction", feature = "System+Xml+Schema+XdrBuilder+XdrInitFunction")]
    class XdrBuilder_XdrInitFunction: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(builder: __il::Gc<crate::System::Xml::Schema::XdrBuilder>, obj: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
