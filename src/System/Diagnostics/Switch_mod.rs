use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+Switch")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "Switch", feature = "System+Diagnostics+Switch")]
    class Switch: __il::Il2CppObject, contract = Switch_Methods {
        fields {
            pub switchSettings: __il::Gc<__il::Il2CppObject>,
            pub description: __il::Gc<__il::Il2CppString>,
            pub displayName: __il::Gc<__il::Il2CppString>,
            pub switchSetting: i32,
            pub initialized: bool,
            pub initializing: bool,
            pub switchValueString: __il::Gc<__il::Il2CppString>,
            pub defaultValue: __il::Gc<__il::Il2CppString>,
            pub m_intializedLock: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Initialize();
            inst fn InitializeConfigSettings() -> bool;
            inst fn InitializeWithStatus() -> bool;
            ctor fn New_Il2CppString1(displayName: __il::Gc<__il::Il2CppString>, description: __il::Gc<__il::Il2CppString>, defaultSwitchValue: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString0(displayName: __il::Gc<__il::Il2CppString>, description: __il::Gc<__il::Il2CppString>);
            virtual(4) fn OnSwitchSettingChanged();
            virtual(5) fn OnValueChanged();
            inst fn _ctor_Il2CppString1(displayName: __il::Gc<__il::Il2CppString>, description: __il::Gc<__il::Il2CppString>, defaultSwitchValue: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString0(displayName: __il::Gc<__il::Il2CppString>, description: __il::Gc<__il::Il2CppString>) = ".ctor";
            static fn _pruneCachedSwitches();
            inst fn get_IntializedLock() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_SwitchSetting() -> i32;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn set_SwitchSetting(value: i32);
        }
    }
}
