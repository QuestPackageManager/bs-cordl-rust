use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Configuration+ServicePointManagerElement")]
cordl_type! {
    #[il2cpp("System.Net.Configuration", "ServicePointManagerElement", feature = "System+Net+Configuration+ServicePointManagerElement")]
    class ServicePointManagerElement: crate::System::Configuration::ConfigurationElement {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_Properties() -> __il::Gc<crate::System::Configuration::ConfigurationPropertyCollection>;
        }
    }
}
