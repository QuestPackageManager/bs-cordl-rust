use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+AssemblyConfigurationAttribute")]
cordl_type! {
    #[il2cpp("System.Reflection", "AssemblyConfigurationAttribute", feature = "System+Reflection+AssemblyConfigurationAttribute")]
    class AssemblyConfigurationAttribute: crate::System::Attribute {
        fields {
            pub _Configuration_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(configuration: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(configuration: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
