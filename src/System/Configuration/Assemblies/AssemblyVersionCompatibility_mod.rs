use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Configuration+Assemblies+AssemblyVersionCompatibility")]
cordl_type! {
    #[il2cpp("System.Configuration.Assemblies", "AssemblyVersionCompatibility")]
    enum AssemblyVersionCompatibility: i32 {
        SameDomain = 3i32,
        SameMachine = 1i32,
        SameProcess = 2i32,
    }
}
