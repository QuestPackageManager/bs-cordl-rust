use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Configuration+IgnoreSection")]
cordl_type! {
    #[il2cpp("System.Configuration", "IgnoreSection", feature = "System+Configuration+IgnoreSection")]
    class IgnoreSection: crate::System::Configuration::ConfigurationSection {
        methods {
            virtual(8) fn DeserializeSection(xmlReader: __il::Gc<crate::System::Xml::XmlReader>);
            virtual(5) fn IsModified() -> bool;
            ctor fn New();
            virtual(6) fn Reset(parentSection: __il::Gc<crate::System::Configuration::ConfigurationElement>);
            virtual(7) fn ResetModified();
            virtual(9) fn SerializeSection(parentSection: __il::Gc<crate::System::Configuration::ConfigurationElement>, name: __il::Gc<__il::Il2CppString>, saveMode: crate::System::Configuration::ConfigurationSaveMode) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_Properties() -> __il::Gc<crate::System::Configuration::ConfigurationPropertyCollection>;
        }
    }
}
