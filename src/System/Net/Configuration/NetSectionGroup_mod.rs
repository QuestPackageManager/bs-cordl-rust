use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Configuration+NetSectionGroup")]
cordl_type! {
    #[il2cpp("System.Net.Configuration", "NetSectionGroup", feature = "System+Net+Configuration+NetSectionGroup")]
    class NetSectionGroup: crate::System::Configuration::ConfigurationSectionGroup {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
