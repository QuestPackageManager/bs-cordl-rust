use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+XmlIgnoreNamespaceReader")]
cordl_type! {
    #[il2cpp("System.Data", "XmlIgnoreNamespaceReader", feature = "System+Data+XmlIgnoreNamespaceReader")]
    class XmlIgnoreNamespaceReader: crate::System::Xml::XmlNodeReader {
        fields {
            pub _namespacesToIgnore: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            virtual(46) fn MoveToFirstAttribute() -> bool;
            virtual(47) fn MoveToNextAttribute() -> bool;
            ctor fn New(xdoc: __il::Gc<crate::System::Xml::XmlDocument>, namespacesToIgnore: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(xdoc: __il::Gc<crate::System::Xml::XmlDocument>, namespacesToIgnore: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
        }
    }
}
