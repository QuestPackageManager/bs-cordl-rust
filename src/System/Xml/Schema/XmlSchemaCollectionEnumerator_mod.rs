use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaCollectionEnumerator")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaCollectionEnumerator", feature = "System+Xml+Schema+XmlSchemaCollectionEnumerator")]
    class XmlSchemaCollectionEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub enumerator: __il::Gc<crate::System::Collections::IDictionaryEnumerator>,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(collection: __il::Gc<crate::System::Collections::Hashtable>);
            inst fn System_Collections_IEnumerator_MoveNext() -> bool = "System.Collections.IEnumerator.MoveNext";
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(collection: __il::Gc<crate::System::Collections::Hashtable>) = ".ctor";
            inst fn get_Current() -> __il::Gc<crate::System::Xml::Schema::XmlSchema>;
            inst fn get_CurrentNode() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaCollectionNode>;
        }
    }
}
