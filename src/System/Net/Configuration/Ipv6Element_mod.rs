use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Configuration+Ipv6Element")]
cordl_type! {
    #[il2cpp("System.Net.Configuration", "Ipv6Element", feature = "System+Net+Configuration+Ipv6Element")]
    class Ipv6Element: crate::System::Configuration::ConfigurationElement {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_Properties() -> __il::Gc<crate::System::Configuration::ConfigurationPropertyCollection>;
        }
    }
}
