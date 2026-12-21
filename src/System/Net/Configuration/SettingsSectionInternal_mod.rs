use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Configuration+SettingsSectionInternal")]
cordl_type! {
    #[il2cpp("System.Net.Configuration", "SettingsSectionInternal", feature = "System+Net+Configuration+SettingsSectionInternal")]
    class SettingsSectionInternal: __il::Il2CppObject {
        fields {
            pub HttpListenerUnescapeRequestUrl: bool,
            pub IPProtectionLevel: crate::System::Net::Sockets::IPProtectionLevel,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Ipv6Enabled() -> bool;
            static fn get_Section() -> __il::Gc<crate::System::Net::Configuration::SettingsSectionInternal>;
        }
    }
}
