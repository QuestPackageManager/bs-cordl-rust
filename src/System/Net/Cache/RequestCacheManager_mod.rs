use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Cache+RequestCacheManager")]
cordl_type! {
    #[il2cpp("System.Net.Cache", "RequestCacheManager", feature = "System+Net+Cache+RequestCacheManager")]
    class RequestCacheManager: __il::Il2CppObject {
        methods {
            static fn GetBinding(internedScheme: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Net::Cache::RequestCacheBinding>;
            static fn LoadConfigSettings();
        }
    }
}
