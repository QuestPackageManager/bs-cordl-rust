use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+AppContext")]
cordl_type! {
    #[il2cpp("System", "AppContext", feature = "System+AppContext")]
    class AppContext: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+AppContext+SwitchValueState")]
            pub SwitchValueState = crate::System::AppContext_SwitchValueState;
        }
        methods {
            static fn InitializeDefaultSwitchValues();
            static fn TryGetSwitch(switchName: __il::Gc<__il::Il2CppString>, isEnabled: __il::ByRefMut<bool>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+AppContext+SwitchValueState")]
cordl_type! {
    #[il2cpp("System", "AppContext/SwitchValueState")]
    enum AppContext_SwitchValueState: i32 {
        HasFalseValue = 1i32,
        HasLookedForOverride = 4i32,
        HasTrueValue = 2i32,
        UnknownValue = 8i32,
    }
}
