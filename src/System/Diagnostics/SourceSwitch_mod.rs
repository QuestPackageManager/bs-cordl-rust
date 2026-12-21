use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+SourceSwitch")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "SourceSwitch", feature = "System+Diagnostics+SourceSwitch")]
    class SourceSwitch: crate::System::Diagnostics::Switch {
        methods {
            ctor fn New(displayName: __il::Gc<__il::Il2CppString>, defaultSwitchValue: __il::Gc<__il::Il2CppString>);
            virtual(5) fn OnValueChanged();
            inst fn _ctor(displayName: __il::Gc<__il::Il2CppString>, defaultSwitchValue: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Level() -> crate::System::Diagnostics::SourceLevels;
            inst fn set_Level(value: crate::System::Diagnostics::SourceLevels);
        }
    }
}
