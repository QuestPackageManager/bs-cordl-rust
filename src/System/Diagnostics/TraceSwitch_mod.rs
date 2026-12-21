use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+TraceSwitch")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "TraceSwitch", feature = "System+Diagnostics+TraceSwitch")]
    class TraceSwitch: crate::System::Diagnostics::Switch {
        methods {
            ctor fn New(displayName: __il::Gc<__il::Il2CppString>, description: __il::Gc<__il::Il2CppString>);
            virtual(4) fn OnSwitchSettingChanged();
            virtual(5) fn OnValueChanged();
            inst fn _ctor(displayName: __il::Gc<__il::Il2CppString>, description: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
