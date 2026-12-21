use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Configuration+WebRequestModulesSection")]
cordl_type! {
    #[il2cpp("System.Net.Configuration", "WebRequestModulesSection", feature = "System+Net+Configuration+WebRequestModulesSection")]
    class WebRequestModulesSection: crate::System::Configuration::ConfigurationSection {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_Properties() -> __il::Gc<crate::System::Configuration::ConfigurationPropertyCollection>;
        }
    }
}
