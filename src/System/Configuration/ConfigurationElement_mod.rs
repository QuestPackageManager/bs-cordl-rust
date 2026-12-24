use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Configuration+ConfigurationElement")]
cordl_type! {
    #[il2cpp("System.Configuration", "ConfigurationElement", feature = "System+Configuration+ConfigurationElement")]
    class ConfigurationElement: __il::Il2CppObject, contract = ConfigurationElement_Methods {
        methods {
            virtual(5) fn IsModified() -> bool;
            virtual(6) fn Reset(parentElement: __il::Gc<crate::System::Configuration::ConfigurationElement>);
            virtual(7) fn ResetModified();
            virtual(4) fn get_Properties() -> __il::Gc<crate::System::Configuration::ConfigurationPropertyCollection>;
        }
    }
}
