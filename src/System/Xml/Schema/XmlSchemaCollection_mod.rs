use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaCollection")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaCollection", feature = "System+Xml+Schema+XmlSchemaCollection")]
    class XmlSchemaCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub collection: __il::Gc<crate::System::Collections::Hashtable>,
            pub nameTable: __il::Gc<crate::System::Xml::XmlNameTable>,
            pub schemaNames: __il::Gc<crate::System::Xml::Schema::SchemaNames>,
            pub wLock: __il::Gc<crate::System::Threading::ReaderWriterLock>,
            pub timeout: i32,
            pub isThreadSafe: bool,
            pub validationEventHandler: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>,
            pub xmlResolver: __il::Gc<crate::System::Xml::XmlResolver>,
        }
        methods {
            inst fn Add_SchemaInfo_XmlSchema__cordl_bool0(ns: __il::Gc<__il::Il2CppString>, schemaInfo: __il::Gc<crate::System::Xml::Schema::SchemaInfo>, schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, compile: bool) -> __il::Gc<crate::System::Xml::Schema::XmlSchema> = "Add";
            inst fn Add_SchemaInfo_XmlSchema__cordl_bool_XmlResolver1(ns: __il::Gc<__il::Il2CppString>, schemaInfo: __il::Gc<crate::System::Xml::Schema::SchemaInfo>, schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>, compile: bool, resolver: __il::Gc<crate::System::Xml::XmlResolver>) -> __il::Gc<crate::System::Xml::Schema::XmlSchema> = "Add";
            inst fn Add_XmlSchemaCollectionNode2(ns: __il::Gc<__il::Il2CppString>, node: __il::Gc<crate::System::Xml::Schema::XmlSchemaCollectionNode>) = "Add";
            inst fn GetEnumerator() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaCollectionEnumerator>;
            inst fn GetSchemaInfo(ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Schema::SchemaInfo>;
            inst fn GetSchemaNames(nt: __il::Gc<crate::System::Xml::XmlNameTable>) -> __il::Gc<crate::System::Xml::Schema::SchemaNames>;
            ctor fn New(nametable: __il::Gc<crate::System::Xml::XmlNameTable>);
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_Count() -> i32 = "System.Collections.ICollection.get_Count";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(nametable: __il::Gc<crate::System::Xml::XmlNameTable>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_EventHandler() -> __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>;
            inst fn get_Item(ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Schema::XmlSchema>;
            inst fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
            inst fn set_EventHandler(value: __il::Gc<crate::System::Xml::Schema::ValidationEventHandler>);
            inst fn set_XmlResolver(value: __il::Gc<crate::System::Xml::XmlResolver>);
        }
    }
}
