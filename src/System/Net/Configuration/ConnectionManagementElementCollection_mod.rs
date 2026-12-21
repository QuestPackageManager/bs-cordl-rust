use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Configuration+ConnectionManagementElementCollection")]
cordl_type! {
    #[il2cpp("System.Net.Configuration", "ConnectionManagementElementCollection", feature = "System+Net+Configuration+ConnectionManagementElementCollection")]
    class ConnectionManagementElementCollection: crate::System::Configuration::ConfigurationElementCollection {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
