use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+DiagnosticsConfigurationHandler")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "DiagnosticsConfigurationHandler", feature = "System+Diagnostics+DiagnosticsConfigurationHandler")]
    class DiagnosticsConfigurationHandler: __il::Il2CppObject {
        implements {
            crate::System::Configuration::IConfigurationSectionHandler,
        }
        methods {
            virtual(4) fn Create(parent: __il::Gc<__il::Il2CppObject>, configContext: __il::Gc<__il::Il2CppObject>, section: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
