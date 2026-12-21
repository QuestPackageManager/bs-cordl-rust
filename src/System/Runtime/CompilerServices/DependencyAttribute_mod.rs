use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+DependencyAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "DependencyAttribute", feature = "System+Runtime+CompilerServices+DependencyAttribute")]
    class DependencyAttribute: crate::System::Attribute {
        fields {
            pub dependentAssembly: __il::Gc<__il::Il2CppString>,
            pub loadHint: crate::System::Runtime::CompilerServices::LoadHint,
        }
        methods {
            ctor fn New(dependentAssemblyArgument: __il::Gc<__il::Il2CppString>, loadHintArgument: crate::System::Runtime::CompilerServices::LoadHint);
            inst fn _ctor(dependentAssemblyArgument: __il::Gc<__il::Il2CppString>, loadHintArgument: crate::System::Runtime::CompilerServices::LoadHint) = ".ctor";
        }
    }
}
