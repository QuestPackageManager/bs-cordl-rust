use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Configuration+ConfigurationSaveMode")]
cordl_type! {
    #[il2cpp("System.Configuration", "ConfigurationSaveMode")]
    enum ConfigurationSaveMode: i32 {
        Full = 2i32,
        Minimal = 1i32,
        Modified = 0i32,
    }
}
