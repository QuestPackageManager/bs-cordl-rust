use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRSettings")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRSettings", feature = "OVR+OpenVR+CVRSettings")]
    class CVRSettings: __il::Il2CppObject {
        fields {
            pub FnTable: crate::OVR::OpenVR::IVRSettings,
        }
        methods {
            inst fn GetBool(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>) -> bool;
            inst fn GetFloat(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>) -> f32;
            inst fn GetInt32(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>) -> i32;
            inst fn GetSettingsErrorNameFromEnum(eError: crate::OVR::OpenVR::EVRSettingsError) -> __il::Gc<__il::Il2CppString>;
            inst fn GetString(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, pchValue: __il::Gc<crate::System::Text::StringBuilder>, unValueLen: u32, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>);
            ctor fn New(pInterface: crate::System::IntPtr);
            inst fn RemoveKeyInSection(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>);
            inst fn RemoveSection(pchSection: __il::Gc<__il::Il2CppString>, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>);
            inst fn SetBool(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, bValue: bool, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>);
            inst fn SetFloat(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, flValue: f32, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>);
            inst fn SetInt32(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, nValue: i32, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>);
            inst fn SetString(pchSection: __il::Gc<__il::Il2CppString>, pchSettingsKey: __il::Gc<__il::Il2CppString>, pchValue: __il::Gc<__il::Il2CppString>, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>);
            inst fn Sync(bForce: bool, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRSettingsError>) -> bool;
            inst fn _ctor(pInterface: crate::System::IntPtr) = ".ctor";
        }
    }
}
