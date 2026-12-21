use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Configuration+ConnectionManagementSection")]
cordl_type! {
    #[il2cpp("System.Net.Configuration", "ConnectionManagementSection", feature = "System+Net+Configuration+ConnectionManagementSection")]
    class ConnectionManagementSection: crate::System::Configuration::ConfigurationSection {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_Properties() -> __il::Gc<crate::System::Configuration::ConfigurationPropertyCollection>;
        }
    }
}
