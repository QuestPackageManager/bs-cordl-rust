use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+BaseProcessor")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "BaseProcessor", feature = "System+Xml+Schema+BaseProcessor")]
    class BaseProcessor: __il::Il2CppObject {
        fields {
            pub nameTable: __il::Gc<crate::System::Xml::XmlNameTable>,
            pub schemaNames: __il::Gc<crate::System::Xml::Schema::SchemaNames>,
            pub eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>,
            pub compilationSettings: __il::Gc<crate::System::Xml::Schema::XmlSchemaCompilationSettings>,
            pub errorCount: i32,
            pub NsXml: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn AddToTable(table: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>, qname: __il::Gc<crate::System::Xml::XmlQualifiedName>, item: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            inst fn IsValidAttributeGroupRedefine(existingObject: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>, item: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>, table: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>) -> bool;
            inst fn IsValidGroupRedefine(existingObject: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>, item: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>, table: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>) -> bool;
            inst fn IsValidTypeRedefine(existingObject: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>, item: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>, table: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>) -> bool;
            ctor fn New_XmlNameTable_SchemaNames_ValidationEventHandler0(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, schemaNames: __il::Gc<crate::System::Xml::Schema::SchemaNames>, eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>);
            ctor fn New_XmlSchemaCompilationSettings1(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, schemaNames: __il::Gc<crate::System::Xml::Schema::SchemaNames>, eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>, compilationSettings: __il::Gc<crate::System::Xml::Schema::XmlSchemaCompilationSettings>);
            inst fn SendValidationEventNoThrow(e: __il::Gc<crate::System::Xml::Schema::XmlSchemaException>, severity: crate::System::Xml::Schema::XmlSeverityType);
            inst fn SendValidationEvent_Il2CppString_Il2CppArray_Exception_XmlSchemaObject3(code: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, innerException: __il::Gc<crate::System::Exception>, source: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>) = "SendValidationEvent";
            inst fn SendValidationEvent_Il2CppString_Il2CppString_Il2CppString_Il2CppString_i32_i32_4(code: __il::Gc<__il::Il2CppString>, msg1: __il::Gc<__il::Il2CppString>, msg2: __il::Gc<__il::Il2CppString>, sourceUri: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32) = "SendValidationEvent";
            inst fn SendValidationEvent_Il2CppString_Il2CppString_Il2CppString_XmlSchemaObject2(code: __il::Gc<__il::Il2CppString>, msg1: __il::Gc<__il::Il2CppString>, msg2: __il::Gc<__il::Il2CppString>, source: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>) = "SendValidationEvent";
            inst fn SendValidationEvent_Il2CppString_Il2CppString_XmlSchemaObject1(code: __il::Gc<__il::Il2CppString>, msg: __il::Gc<__il::Il2CppString>, source: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>) = "SendValidationEvent";
            inst fn SendValidationEvent_Il2CppString_Il2CppString_XmlSchemaObject_XmlSeverityType7(code: __il::Gc<__il::Il2CppString>, msg: __il::Gc<__il::Il2CppString>, source: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>, severity: crate::System::Xml::Schema::XmlSeverityType) = "SendValidationEvent";
            inst fn SendValidationEvent_Il2CppString_XmlSchemaObject0(code: __il::Gc<__il::Il2CppString>, source: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>) = "SendValidationEvent";
            inst fn SendValidationEvent_Il2CppString_XmlSchemaObject_XmlSeverityType5(code: __il::Gc<__il::Il2CppString>, source: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>, severity: crate::System::Xml::Schema::XmlSeverityType) = "SendValidationEvent";
            inst fn SendValidationEvent_XmlSchemaException6(e: __il::Gc<crate::System::Xml::Schema::XmlSchemaException>) = "SendValidationEvent";
            inst fn SendValidationEvent_XmlSchemaException_XmlSeverityType8(e: __il::Gc<crate::System::Xml::Schema::XmlSchemaException>, severity: crate::System::Xml::Schema::XmlSeverityType) = "SendValidationEvent";
            inst fn _ctor_XmlNameTable_SchemaNames_ValidationEventHandler0(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, schemaNames: __il::Gc<crate::System::Xml::Schema::SchemaNames>, eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>) = ".ctor";
            inst fn _ctor_XmlSchemaCompilationSettings1(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, schemaNames: __il::Gc<crate::System::Xml::Schema::SchemaNames>, eventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>, compilationSettings: __il::Gc<crate::System::Xml::Schema::XmlSchemaCompilationSettings>) = ".ctor";
            inst fn get_CompilationSettings() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaCompilationSettings>;
            inst fn get_EventHandler() -> __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>;
            inst fn get_HasErrors() -> bool;
            inst fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
            inst fn get_SchemaNames() -> __il::Gc<crate::System::Xml::Schema::SchemaNames>;
        }
    }
}
