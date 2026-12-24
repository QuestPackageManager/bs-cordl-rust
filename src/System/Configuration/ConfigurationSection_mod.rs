use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Configuration+ConfigurationSection")]
cordl_type! {
    #[il2cpp("System.Configuration", "ConfigurationSection", feature = "System+Configuration+ConfigurationSection")]
    class ConfigurationSection: crate::System::Configuration::ConfigurationElement, contract = ConfigurationSection_Methods {
        methods {
            virtual(8) fn DeserializeSection(reader: __il::Gc<crate::System::Xml::XmlReader>);
            virtual(5) fn IsModified() -> bool;
            virtual(7) fn ResetModified();
            virtual(9) fn SerializeSection(parentElement: __il::Gc<crate::System::Configuration::ConfigurationElement>, name: __il::Gc<__il::Il2CppString>, saveMode: crate::System::Configuration::ConfigurationSaveMode) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
