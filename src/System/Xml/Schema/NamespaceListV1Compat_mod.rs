use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+NamespaceListV1Compat")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "NamespaceListV1Compat", feature = "System+Xml+Schema+NamespaceListV1Compat")]
    class NamespaceListV1Compat: crate::System::Xml::Schema::NamespaceList {
        methods {
            virtual(4) fn Allows(ns: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(namespaces: __il::Gc<__il::Il2CppString>, targetNamespace: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(namespaces: __il::Gc<__il::Il2CppString>, targetNamespace: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
