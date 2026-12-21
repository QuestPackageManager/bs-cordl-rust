use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Configuration+DefaultProxySection")]
cordl_type! {
    #[il2cpp("System.Net.Configuration", "DefaultProxySection", feature = "System+Net+Configuration+DefaultProxySection")]
    class DefaultProxySection: crate::System::Configuration::ConfigurationSection {
        methods {
            ctor fn New();
            virtual(6) fn Reset(parentElement: __il::Gc<crate::System::Configuration::ConfigurationElement>);
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_Properties() -> __il::Gc<crate::System::Configuration::ConfigurationPropertyCollection>;
        }
    }
}
