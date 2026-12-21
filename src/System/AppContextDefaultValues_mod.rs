use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+AppContextDefaultValues")]
cordl_type! {
    #[il2cpp("System", "AppContextDefaultValues", feature = "System+AppContextDefaultValues")]
    class AppContextDefaultValues: __il::Il2CppObject {
        methods {
            static fn PopulateDefaultValues();
            static fn TryGetSwitchOverride(switchName: __il::Gc<__il::Il2CppString>, overrideValue: __il::ByRefMut<bool>) -> bool;
        }
    }
}
