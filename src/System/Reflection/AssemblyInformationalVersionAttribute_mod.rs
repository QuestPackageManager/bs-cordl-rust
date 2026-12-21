use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+AssemblyInformationalVersionAttribute")]
cordl_type! {
    #[il2cpp("System.Reflection", "AssemblyInformationalVersionAttribute", feature = "System+Reflection+AssemblyInformationalVersionAttribute")]
    class AssemblyInformationalVersionAttribute: crate::System::Attribute {
        fields {
            pub _InformationalVersion_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(informationalVersion: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(informationalVersion: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
