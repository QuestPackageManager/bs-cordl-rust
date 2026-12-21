use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+RazorImportNamespaceAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "RazorImportNamespaceAttribute", feature = "JetBrains+Annotations+RazorImportNamespaceAttribute")]
    class RazorImportNamespaceAttribute: crate::System::Attribute {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
