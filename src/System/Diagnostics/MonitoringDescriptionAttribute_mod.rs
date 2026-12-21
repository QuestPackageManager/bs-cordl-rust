use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+MonitoringDescriptionAttribute")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "MonitoringDescriptionAttribute", feature = "System+Diagnostics+MonitoringDescriptionAttribute")]
    class MonitoringDescriptionAttribute: crate::System::ComponentModel::DescriptionAttribute {
        methods {
            ctor fn New(description: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(description: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(7) fn get_Description() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
