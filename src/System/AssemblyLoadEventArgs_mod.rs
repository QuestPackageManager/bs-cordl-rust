use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+AssemblyLoadEventArgs")]
cordl_type! {
    #[il2cpp("System", "AssemblyLoadEventArgs", feature = "System+AssemblyLoadEventArgs")]
    class AssemblyLoadEventArgs: crate::System::EventArgs {
        fields {
            pub _LoadedAssembly_k__BackingField: __il::Gc<crate::System::Reflection::Assembly>,
        }
        methods {
            ctor fn New(loadedAssembly: __il::Gc<crate::System::Reflection::Assembly>);
            inst fn _ctor(loadedAssembly: __il::Gc<crate::System::Reflection::Assembly>) = ".ctor";
        }
    }
}
