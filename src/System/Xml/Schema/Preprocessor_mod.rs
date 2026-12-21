use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Preprocessor")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Preprocessor", feature = "System+Xml+Schema+Preprocessor")]
    class Preprocessor: crate::System::Xml::Schema::BaseProcessor {
        fields {
            pub Xmlns: __il::Gc<__il::Il2CppString>,
            pub NsXsi: __il::Gc<__il::Il2CppString>,
            pub targetNamespace: __il::Gc<__il::Il2CppString>,
            pub rootSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>,
            pub currentSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>,
            pub elementFormDefault: crate::System::Xml::Schema::XmlSchemaForm,
            pub attributeFormDefault: crate::System::Xml::Schema::XmlSchemaForm,
            pub blockDefault: crate::System::Xml::Schema::XmlSchemaDerivationMethod,
            pub finalDefault: crate::System::Xml::Schema::XmlSchemaDerivationMethod,
            pub schemaLocations: __il::Gc<crate::System::Collections::Hashtable>,
            pub chameleonSchemas: __il::Gc<crate::System::Collections::Hashtable>,
            pub referenceNamespaces: __il::Gc<crate::System::Collections::Hashtable>,
            pub processedExternals: __il::Gc<crate::System::Collections::Hashtable>,
            pub lockList: __il::Gc<crate::System::Collections::SortedList>,
            pub readerSettings: __il::Gc<crate::System::Xml::XmlReaderSettings>,
            pub rootSchemaForRedefine: __il::Gc<crate::System::Xml::Schema::XmlSchema>,
            pub redefinedList: __il::Gc<crate::System::Collections::ArrayList>,
            pub xmlResolver: __il::Gc<crate::System::Xml::XmlResolver>,
        }
        methods {
            inst fn BuildRefNamespaces(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>);
            inst fn BuildSchemaList(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>);
            inst fn CheckRefinedAttributeGroup(attributeGroup: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttributeGroup>);
            inst fn CheckRefinedComplexType(ctype: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>);
            inst fn CheckRefinedGroup(group: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroup>);
            inst fn CheckRefinedSimpleType(stype: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>);
            inst fn Cleanup(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>);
            inst fn CleanupRedefine(include: __il::Gc<crate::System::Xml::Schema::XmlSchemaExternal>);
            inst fn CopyIncludedComponents(includedSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>);
            inst fn CountGroupSelfReference(items: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>, name: __il::Gc<crate::System::Xml::XmlQualifiedName>, redefined: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroup>) -> i32;
            inst fn Execute(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, targetNamespace: __il::Gc<__il::Il2CppString>, loadExternals: bool) -> bool;
            static fn GetBuildInSchema() -> __il::Gc<crate::System::Xml::Schema::XmlSchema>;
            inst fn GetChameleonSchema(targetNamespace: __il::Gc<__il::Il2CppString>, schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>) -> __il::Gc<crate::System::Xml::Schema::XmlSchema>;
            inst fn GetIncludedSet(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, includesList: __il::Gc<crate::System::Collections::ArrayList>);
            static fn GetParentSchema(currentSchemaObject: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>) -> __il::Gc<crate::System::Xml::Schema::XmlSchema>;
            inst fn GetSchemaEntity(ruri: __il::Gc<crate::System::Uri>) -> __il::Gc<__il::Il2CppObject>;
            inst fn LoadExternals(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>);
            ctor fn New(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, schemaNames: __il::Gc<crate::System::Xml::Schema::SchemaNames>, eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>, compilationSettings: __il::Gc<crate::System::Xml::Schema::XmlSchemaCompilationSettings>);
            inst fn ParseUri(uri: __il::Gc<__il::Il2CppString>, code: __il::Gc<__il::Il2CppString>, sourceSchemaObject: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            inst fn Preprocess(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, targetNamespace: __il::Gc<__il::Il2CppString>, imports: __il::Gc<crate::System::Collections::ArrayList>);
            inst fn PreprocessAnnotation_XmlSchemaAnnotation1(annotation: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotation>) = "PreprocessAnnotation";
            inst fn PreprocessAnnotation_XmlSchemaObject0(schemaObject: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>) = "PreprocessAnnotation";
            inst fn PreprocessAttribute(attribute: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute>);
            inst fn PreprocessAttributeContent(attribute: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute>);
            inst fn PreprocessAttributeGroup(attributeGroup: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttributeGroup>);
            inst fn PreprocessAttributes(attributes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>, anyAttribute: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>, parent: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            inst fn PreprocessComplexType(complexType: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>, local: bool);
            inst fn PreprocessElement(element: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>);
            inst fn PreprocessElementContent(element: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>);
            inst fn PreprocessGroup(group: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroup>);
            inst fn PreprocessIdentityConstraint(constraint: __il::Gc<crate::System::Xml::Schema::XmlSchemaIdentityConstraint>);
            inst fn PreprocessLocalAttribute(attribute: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute>);
            inst fn PreprocessLocalElement(element: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>);
            inst fn PreprocessNotation(notation: __il::Gc<crate::System::Xml::Schema::XmlSchemaNotation>);
            inst fn PreprocessParticle(particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaParticle>);
            inst fn PreprocessRedefine(redefineEntry: __il::Gc<crate::System::Xml::Schema::RedefineEntry>);
            inst fn PreprocessSimpleType(simpleType: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>, local: bool);
            inst fn ResolveSchemaLocationUri(enclosingSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, location: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Uri>;
            inst fn SetParent(child: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>, parent: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            inst fn SetSchemaDefaults(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>);
            inst fn ValidateIdAttribute(xso: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            inst fn ValidateNameAttribute(xso: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            inst fn ValidateQNameAttribute(xso: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>, attributeName: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn _ctor(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, schemaNames: __il::Gc<crate::System::Xml::Schema::SchemaNames>, eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>, compilationSettings: __il::Gc<crate::System::Xml::Schema::XmlSchemaCompilationSettings>) = ".ctor";
            inst fn get_RootSchema() -> __il::Gc<crate::System::Xml::Schema::XmlSchema>;
            inst fn set_ChameleonSchemas(value: __il::Gc<crate::System::Collections::Hashtable>);
            inst fn set_ReaderSettings(value: __il::Gc<crate::System::Xml::XmlReaderSettings>);
            inst fn set_SchemaLocations(value: __il::Gc<crate::System::Collections::Hashtable>);
            inst fn set_XmlResolver(value: __il::Gc<crate::System::Xml::XmlResolver>);
        }
    }
}
