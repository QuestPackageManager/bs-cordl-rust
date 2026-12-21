use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+AssemblyTitleAttribute")]
cordl_type! {
    #[il2cpp("System.Reflection", "AssemblyTitleAttribute", feature = "System+Reflection+AssemblyTitleAttribute")]
    class AssemblyTitleAttribute: crate::System::Attribute {
        fields {
            pub _Title_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(title: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(title: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
