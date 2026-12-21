use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlSerializerNamespaces")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlSerializerNamespaces", feature = "System+Xml+Serialization+XmlSerializerNamespaces")]
    class XmlSerializerNamespaces: __il::Il2CppObject {
        fields {
            pub namespaces: __il::Gc<crate::System::Collections::Hashtable>,
        }
        methods {
            inst fn Add(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            inst fn AddInternal(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn ToArray() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlQualifiedName>>>;
            inst fn _ctor() = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_NamespaceList() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn get_Namespaces() -> __il::Gc<crate::System::Collections::Hashtable>;
            inst fn set_Namespaces(value: __il::Gc<crate::System::Collections::Hashtable>);
        }
    }
}
