use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+NamespaceResolver")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "NamespaceResolver", feature = "System+Xml+Linq+NamespaceResolver")]
    struct NamespaceResolver {
        fields {
            pub _scope: i32,
            pub _declaration: __il::Gc<crate::System::Xml::Linq::NamespaceResolver_NamespaceDeclaration>,
            pub _rover: __il::Gc<crate::System::Xml::Linq::NamespaceResolver_NamespaceDeclaration>,
        }
        types {
            #[cfg(feature = "System+Xml+Linq+NamespaceResolver+NamespaceDeclaration")]
            pub NamespaceDeclaration = crate::System::Xml::Linq::NamespaceResolver_NamespaceDeclaration;
        }
        methods {
            inst fn Add(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<crate::System::Xml::Linq::XNamespace>);
            inst fn AddFirst(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<crate::System::Xml::Linq::XNamespace>);
            inst fn GetPrefixOfNamespace(ns: __il::Gc<crate::System::Xml::Linq::XNamespace>, allowDefaultNamespace: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn PopScope();
            inst fn PushScope();
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Linq+NamespaceResolver+NamespaceDeclaration")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "NamespaceResolver/NamespaceDeclaration", feature = "System+Xml+Linq+NamespaceResolver+NamespaceDeclaration")]
    class NamespaceResolver_NamespaceDeclaration: __il::Il2CppObject {
        fields {
            pub prefix: __il::Gc<__il::Il2CppString>,
            pub ns: __il::Gc<crate::System::Xml::Linq::XNamespace>,
            pub scope: i32,
            pub prev: __il::Gc<crate::System::Xml::Linq::NamespaceResolver_NamespaceDeclaration>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
