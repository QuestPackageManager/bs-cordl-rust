use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaSet")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaSet", feature = "System+Xml+Schema+XmlSchemaSet")]
    class XmlSchemaSet: __il::Il2CppObject {
        fields {
            pub nameTable: __il::Gc<crate::System::Xml::XmlNameTable>,
            pub schemaNames: __il::Gc<crate::System::Xml::Schema::SchemaNames>,
            pub schemas: __il::Gc<crate::System::Collections::SortedList>,
            pub internalEventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>,
            pub eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>,
            pub isCompiled: bool,
            pub schemaLocations: __il::Gc<crate::System::Collections::Hashtable>,
            pub chameleonSchemas: __il::Gc<crate::System::Collections::Hashtable>,
            pub targetNamespaces: __il::Gc<crate::System::Collections::Hashtable>,
            pub compileAll: bool,
            pub cachedCompiledInfo: __il::Gc<crate::System::Xml::Schema::SchemaInfo>,
            pub readerSettings: __il::Gc<crate::System::Xml::XmlReaderSettings>,
            pub schemaForSchema: __il::Gc<crate::System::Xml::Schema::XmlSchema>,
            pub compilationSettings: __il::Gc<crate::System::Xml::Schema::XmlSchemaCompilationSettings>,
            pub elements: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub attributes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub schemaTypes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub substitutionGroups: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub typeExtensions: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub internalSyncObject: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn AddSchemaToSet(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>);
            inst fn AddToTable(table: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>, qname: __il::Gc<crate::System::Xml::XmlQualifiedName>, item: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>) -> bool;
            inst fn Add_Il2CppString_XmlReader_Hashtable3(targetNamespace: __il::Gc<__il::Il2CppString>, reader: __il::Gc<crate::System::Xml::XmlReader>, validatedNamespaces: __il::Gc<crate::System::Collections::Hashtable>) = "Add";
            inst fn Add_Il2CppString_XmlSchema2(targetNamespace: __il::Gc<__il::Il2CppString>, schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>) -> __il::Gc<crate::System::Xml::Schema::XmlSchema> = "Add";
            inst fn Add_XmlSchema1(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>) -> __il::Gc<crate::System::Xml::Schema::XmlSchema> = "Add";
            inst fn Add_XmlSchemaSet0(schemas: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>) = "Add";
            inst fn ClearTables();
            inst fn Compile();
            inst fn Contains(targetNamespace: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn CopyFromCompiledSet(otherSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>);
            inst fn CopyTo(schemas: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::XmlSchema>>>, index: i32);
            inst fn FindSchemaByNSAndUrl(schemaUri: __il::Gc<crate::System::Uri>, ns: __il::Gc<__il::Il2CppString>, locationsTable: __il::Gc<__il::Il2CppArray<crate::System::Collections::DictionaryEntry>>) -> __il::Gc<crate::System::Xml::Schema::XmlSchema>;
            inst fn GetEventHandler() -> __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>;
            inst fn GetResolver() -> __il::Gc<crate::System::Xml::XmlResolver>;
            inst fn GetSchemaByUri(schemaUri: __il::Gc<crate::System::Uri>, schema: __il::ByRefMut<__il::Gc<crate::System::Xml::Schema::XmlSchema>>) -> bool;
            inst fn GetSchemaNames(nt: __il::Gc<crate::System::Xml::XmlNameTable>) -> __il::Gc<crate::System::Xml::Schema::SchemaNames>;
            inst fn GetTargetNamespace(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>) -> __il::Gc<__il::Il2CppString>;
            inst fn InternalValidationCallback(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::Xml::Schema::ValidationEventArgs>);
            inst fn IsSchemaLoaded(schemaUri: __il::Gc<crate::System::Uri>, targetNamespace: __il::Gc<__il::Il2CppString>, schema: __il::ByRefMut<__il::Gc<crate::System::Xml::Schema::XmlSchema>>) -> bool;
            ctor fn New_0();
            ctor fn New_XmlNameTable1(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>);
            inst fn ParseSchema(targetNamespace: __il::Gc<__il::Il2CppString>, reader: __il::Gc<crate::System::Xml::XmlReader>) -> __il::Gc<crate::System::Xml::Schema::XmlSchema>;
            inst fn PreprocessSchema(schema: __il::ByRefMut<__il::Gc<crate::System::Xml::Schema::XmlSchema>>, targetNamespace: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn ProcessNewSubstitutionGroups(substitutionGroupsTable: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>, resolve: bool);
            inst fn Remove(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, forceCompile: bool) -> __il::Gc<crate::System::Xml::Schema::XmlSchema>;
            inst fn RemoveRecursive(schemaToRemove: __il::Gc<crate::System::Xml::Schema::XmlSchema>) -> bool;
            inst fn RemoveSchemaFromCaches(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>);
            inst fn RemoveSchemaFromGlobalTables(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>);
            inst fn Reprocess(schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>) -> __il::Gc<crate::System::Xml::Schema::XmlSchema>;
            inst fn ResolveSubstitutionGroup(substitutionGroup: __il::Gc<crate::System::Xml::Schema::XmlSchemaSubstitutionGroup>, substTable: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>);
            inst fn Schemas_0() -> __il::Gc<crate::System::Collections::ICollection> = "Schemas";
            inst fn Schemas_Il2CppString1(targetNamespace: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::ICollection> = "Schemas";
            inst fn SendValidationEvent(e: __il::Gc<crate::System::Xml::Schema::XmlSchemaException>, severity: crate::System::Xml::Schema::XmlSeverityType);
            inst fn VerifyTables();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_XmlNameTable1(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>) = ".ctor";
            inst fn add_ValidationEventHandler(value: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>);
            inst fn get_CompilationSettings() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaCompilationSettings>;
            inst fn get_CompiledInfo() -> __il::Gc<crate::System::Xml::Schema::SchemaInfo>;
            inst fn get_Count() -> i32;
            inst fn get_GlobalAttributes() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>;
            inst fn get_GlobalElements() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>;
            inst fn get_GlobalTypes() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>;
            inst fn get_InternalSyncObject() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_IsCompiled() -> bool;
            inst fn get_ReaderSettings() -> __il::Gc<crate::System::Xml::XmlReaderSettings>;
            inst fn get_SchemaLocations() -> __il::Gc<crate::System::Collections::Hashtable>;
            inst fn get_SortedSchemas() -> __il::Gc<crate::System::Collections::SortedList>;
            inst fn get_SubstitutionGroups() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>;
            inst fn get_TypeExtensions() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>;
            inst fn remove_ValidationEventHandler(value: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>);
            inst fn set_CompilationSettings(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaCompilationSettings>);
            inst fn set_XmlResolver(value: __il::Gc<crate::System::Xml::XmlResolver>);
        }
    }
}
