use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+NamespaceCache")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "NamespaceCache", feature = "System+Xml+Linq+NamespaceCache")]
    struct NamespaceCache {
        fields {
            pub _ns: __il::Gc<crate::System::Xml::Linq::XNamespace>,
            pub _namespaceName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Get(namespaceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Linq::XNamespace>;
        }
    }
}
