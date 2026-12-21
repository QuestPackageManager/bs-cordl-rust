use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Configuration+PerformanceCountersElement")]
cordl_type! {
    #[il2cpp("System.Net.Configuration", "PerformanceCountersElement", feature = "System+Net+Configuration+PerformanceCountersElement")]
    class PerformanceCountersElement: crate::System::Configuration::ConfigurationElement {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_Properties() -> __il::Gc<crate::System::Configuration::ConfigurationPropertyCollection>;
        }
    }
}
