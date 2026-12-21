use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+TypeForwardedFromAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "TypeForwardedFromAttribute", feature = "System+Runtime+CompilerServices+TypeForwardedFromAttribute")]
    class TypeForwardedFromAttribute: crate::System::Attribute {
        fields {
            pub _AssemblyFullName_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(assemblyFullName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(assemblyFullName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_AssemblyFullName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
