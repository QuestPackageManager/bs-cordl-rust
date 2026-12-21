use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Configuration+DefaultProxySectionInternal")]
cordl_type! {
    #[il2cpp("System.Net.Configuration", "DefaultProxySectionInternal", feature = "System+Net+Configuration+DefaultProxySectionInternal")]
    class DefaultProxySectionInternal: __il::Il2CppObject {
        fields {
            pub webProxy: __il::Gc<crate::System::Net::IWebProxy>,
        }
        methods {
            static fn GetDefaultProxy_UsingOldMonoCode() -> __il::Gc<crate::System::Net::IWebProxy>;
            static fn GetSection() -> __il::Gc<crate::System::Net::Configuration::DefaultProxySectionInternal>;
            static fn GetSystemWebProxy() -> __il::Gc<crate::System::Net::IWebProxy>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_ClassSyncObject() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_WebProxy() -> __il::Gc<crate::System::Net::IWebProxy>;
        }
    }
}
