use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+Management+XRConfigurationDataAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.Management", "XRConfigurationDataAttribute", feature = "UnityEngine+XR+Management+XRConfigurationDataAttribute")]
    class XRConfigurationDataAttribute: crate::System::Attribute {
        fields {
            pub _displayName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _buildSettingsKey_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString_Il2CppString1(displayName: __il::Gc<__il::Il2CppString>, buildSettingsKey: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString1(displayName: __il::Gc<__il::Il2CppString>, buildSettingsKey: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_buildSettingsKey() -> __il::Gc<__il::Il2CppString>;
            inst fn get_displayName() -> __il::Gc<__il::Il2CppString>;
            inst fn set_buildSettingsKey(value: __il::Gc<__il::Il2CppString>);
            inst fn set_displayName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
