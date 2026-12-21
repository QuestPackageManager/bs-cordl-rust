use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaObjectEnumerator")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaObjectEnumerator", feature = "System+Xml+Schema+XmlSchemaObjectEnumerator")]
    class XmlSchemaObjectEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub enumerator: __il::Gc<crate::System::Collections::IEnumerator>,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(enumerator: __il::Gc<crate::System::Collections::IEnumerator>);
            inst fn System_Collections_IEnumerator_MoveNext() -> bool = "System.Collections.IEnumerator.MoveNext";
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(enumerator: __il::Gc<crate::System::Collections::IEnumerator>) = ".ctor";
            inst fn get_Current() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>;
        }
    }
}
