use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ResolveEventArgs")]
cordl_type! {
    #[il2cpp("System", "ResolveEventArgs", feature = "System+ResolveEventArgs")]
    class ResolveEventArgs: crate::System::EventArgs {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _RequestingAssembly_k__BackingField: __il::Gc<crate::System::Reflection::Assembly>,
        }
        methods {
            ctor fn New_Assembly1(name: __il::Gc<__il::Il2CppString>, requestingAssembly: __il::Gc<crate::System::Reflection::Assembly>);
            ctor fn New_Il2CppString0(name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_Assembly1(name: __il::Gc<__il::Il2CppString>, requestingAssembly: __il::Gc<crate::System::Reflection::Assembly>) = ".ctor";
            inst fn _ctor_Il2CppString0(name: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
