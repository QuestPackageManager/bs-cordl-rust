use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchema")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchema", feature = "System+Xml+Schema+XmlSchema")]
    class XmlSchema: crate::System::Xml::Schema::XmlSchemaObject, fields_at = 0x34 {
        fields {
            pub attributeFormDefault: crate::System::Xml::Schema::XmlSchemaForm,
            pub elementFormDefault: crate::System::Xml::Schema::XmlSchemaForm,
            pub blockDefault: crate::System::Xml::Schema::XmlSchemaDerivationMethod,
            pub finalDefault: crate::System::Xml::Schema::XmlSchemaDerivationMethod,
            pub targetNs: __il::Gc<__il::Il2CppString>,
            pub version: __il::Gc<__il::Il2CppString>,
            pub includes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>,
            pub items: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>,
            pub id: __il::Gc<__il::Il2CppString>,
            pub moreAttributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlAttribute>>>,
            pub isCompiled: bool,
            pub isCompiledBySet: bool,
            pub isPreprocessed: bool,
            pub isRedefined: bool,
            pub errorCount: i32,
            pub attributes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub attributeGroups: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub elements: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub types: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub groups: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub notations: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub identityConstraints: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub importedSchemas: __il::Gc<crate::System::Collections::ArrayList>,
            pub importedNamespaces: __il::Gc<crate::System::Collections::ArrayList>,
            pub schemaId: i32,
            pub baseUri: __il::Gc<crate::System::Uri>,
            pub isChameleon: bool,
            pub ids: __il::Gc<crate::System::Collections::Hashtable>,
            pub document: __il::Gc<crate::System::Xml::XmlDocument>,
        }
        methods {
            virtual(10) fn AddAnnotation(annotation: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotation>);
            inst fn Clone() -> __il::Gc<crate::System::Xml::Schema::XmlSchema>;
            inst fn CompileSchema(xsc: __il::Gc<crate::System::Xml::Schema::XmlSchemaCollection>, resolver: __il::Gc<crate::System::Xml::XmlResolver>, schemaInfo: __il::Gc<crate::System::Xml::Schema::SchemaInfo>, ns: __il::Gc<__il::Il2CppString>, validationEventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, CompileContentModel: bool) -> bool;
            inst fn CompileSchemaInSet(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>, compilationSettings: __il::Gc<crate::System::Xml::Schema::XmlSchemaCompilationSettings>);
            inst fn DeepClone() -> __il::Gc<crate::System::Xml::Schema::XmlSchema>;
            inst fn GetExternalSchemasList(extList: __il::Gc<crate::System::Collections::IList>, schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>);
            ctor fn New();
            static fn Read(reader: __il::Gc<crate::System::Xml::XmlReader>, validationEventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>) -> __il::Gc<crate::System::Xml::Schema::XmlSchema>;
            inst fn SetIsCompiled(isCompiled: bool);
            virtual(9) fn SetUnhandledAttributes(moreAttributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlAttribute>>>);
            inst fn _ctor() = ".ctor";
            inst fn get_AttributeFormDefault() -> crate::System::Xml::Schema::XmlSchemaForm;
            inst fn get_AttributeGroups() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>;
            inst fn get_Attributes() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>;
            inst fn get_BaseUri() -> __il::Gc<crate::System::Uri>;
            inst fn get_BlockDefault() -> crate::System::Xml::Schema::XmlSchemaDerivationMethod;
            inst fn get_Document() -> __il::Gc<crate::System::Xml::XmlDocument>;
            inst fn get_ElementFormDefault() -> crate::System::Xml::Schema::XmlSchemaForm;
            inst fn get_Elements() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>;
            inst fn get_ErrorCount() -> i32;
            inst fn get_FinalDefault() -> crate::System::Xml::Schema::XmlSchemaDerivationMethod;
            inst fn get_Groups() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>;
            inst fn get_Id() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_IdAttribute() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IdentityConstraints() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>;
            inst fn get_Ids() -> __il::Gc<crate::System::Collections::Hashtable>;
            inst fn get_ImportedNamespaces() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn get_ImportedSchemas() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn get_Includes() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>;
            inst fn get_IsChameleon() -> bool;
            inst fn get_IsCompiledBySet() -> bool;
            inst fn get_IsPreprocessed() -> bool;
            inst fn get_IsRedefined() -> bool;
            inst fn get_Items() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>;
            inst fn get_Notations() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>;
            inst fn get_SchemaId() -> i32;
            inst fn get_SchemaTypes() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>;
            inst fn get_TargetNamespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Version() -> __il::Gc<__il::Il2CppString>;
            inst fn set_AttributeFormDefault(value: crate::System::Xml::Schema::XmlSchemaForm);
            inst fn set_BaseUri(value: __il::Gc<crate::System::Uri>);
            inst fn set_BlockDefault(value: crate::System::Xml::Schema::XmlSchemaDerivationMethod);
            inst fn set_ElementFormDefault(value: crate::System::Xml::Schema::XmlSchemaForm);
            inst fn set_ErrorCount(value: i32);
            inst fn set_FinalDefault(value: crate::System::Xml::Schema::XmlSchemaDerivationMethod);
            inst fn set_Id(value: __il::Gc<__il::Il2CppString>);
            virtual(8) fn set_IdAttribute(value: __il::Gc<__il::Il2CppString>);
            inst fn set_IsChameleon(value: bool);
            inst fn set_IsCompiledBySet(value: bool);
            inst fn set_IsPreprocessed(value: bool);
            inst fn set_IsRedefined(value: bool);
            inst fn set_TargetNamespace(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Version(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
