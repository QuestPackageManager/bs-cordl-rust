use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+ResourceType")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "ResourceType")]
    enum ResourceType: i32 {
        DSObject = 8i32,
        DSObjectAll = 9i32,
        FileObject = 1i32,
        KernelObject = 6i32,
        LMShare = 5i32,
        Printer = 3i32,
        ProviderDefined = 10i32,
        RegistryKey = 4i32,
        RegistryWow6432Key = 12i32,
        Service = 2i32,
        Unknown = 0i32,
        WindowObject = 7i32,
        WmiGuidObject = 11i32,
    }
}
