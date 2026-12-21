use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+SchemaCollectionPreprocessor")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "SchemaCollectionPreprocessor", feature = "System+Xml+Schema+SchemaCollectionPreprocessor")]
    class SchemaCollectionPreprocessor: crate::System::Xml::Schema::BaseProcessor {
        fields {
            pub schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>,
            pub targetNamespace: __il::Gc<__il::Il2CppString>,
            pub buildinIncluded: bool,
            pub elementFormDefault: crate::System::Xml::Schema::XmlSchemaForm,
            pub attributeFormDefault: crate::System::Xml::Schema::XmlSchemaForm,
            pub blockDefault: crate::System::Xml::Schema::XmlSchemaDerivationMethod,
            pub finalDefault: crate::System::Xml::Schema::XmlSchemaDerivationMethod,
            pub schemaLocations: __il::Gc<crate::System::Collections::Hashtable>,
            pub referenceNamespaces: __il::Gc<crate::System::Collections::Hashtable>,
            pub Xmlns: __il::Gc<__il::Il2CppString>,
            pub xmlResolver: __il::Gc<crate::System::Xml::XmlResolver>,
        }
        types {
            #[cfg(feature = "System+Xml+Schema+SchemaCollectionPreprocessor+Compositor")]
            pub Compositor = crate::System::Xml::Schema::SchemaCollectionPreprocessor_Compositor;
        }
        methods {
            inst fn BuildRefNamespaces(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>);
            inst fn CheckRefinedAttributeGroup(attributeGroup: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttributeGroup>);
            inst fn CheckRefinedComplexType(ctype: __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>);
            inst fn CheckRefinedGroup(group: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroup>);
            inst fn CheckRefinedSimpleType(stype: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>);
            inst fn Cleanup(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>);
            inst fn CountGroupSelfReference(items: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>, name: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> i32;
            inst fn Execute(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, targetNamespace: __il::Gc<__il::Il2CppString>, loadExternals: bool, xsc: __il::Gc<crate::System::Xml::Schema::XmlSchemaCollection>) -> bool;
            inst fn GetSchemaEntity(ruri: __il::Gc<crate::System::Uri>) -> __il::Gc<crate::System::IO::Stream>;
            inst fn LoadExternals(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, xsc: __il::Gc<crate::System::Xml::Schema::XmlSchemaCollection>);
            ctor fn New(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, schemaNames: __il::Gc<crate::System::Xml::Schema::SchemaNames>, eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>);
            inst fn Preprocess(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, targetNamespace: __il::Gc<__il::Il2CppString>, compositor: crate::System::Xml::Schema::SchemaCollectionPreprocessor_Compositor);
            inst fn PreprocessAnnotation(schemaObject: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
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
            inst fn PreprocessRedefine(redefine: __il::Gc<crate::System::Xml::Schema::XmlSchemaRedefine>);
            inst fn PreprocessSimpleType(simpleType: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>, local: bool);
            inst fn ResolveSchemaLocationUri(enclosingSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, location: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Uri>;
            inst fn SetParent(child: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>, parent: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            inst fn ValidateIdAttribute(xso: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            inst fn ValidateNameAttribute(xso: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            inst fn ValidateQNameAttribute(xso: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>, attributeName: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn _ctor(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, schemaNames: __il::Gc<crate::System::Xml::Schema::SchemaNames>, eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>) = ".ctor";
            inst fn set_XmlResolver(value: __il::Gc<crate::System::Xml::XmlResolver>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+SchemaCollectionPreprocessor+Compositor")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "SchemaCollectionPreprocessor/Compositor")]
    enum SchemaCollectionPreprocessor_Compositor: i32 {
        Import = 2i32,
        Include = 1i32,
        Root = 0i32,
    }
}
