use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LightingSettings")]
cordl_type! {
    #[il2cpp("UnityEngine", "LightingSettings", feature = "UnityEngine+LightingSettings")]
    class LightingSettings: crate::UnityEngine::Object, marker = UnityObject {
        methods {
            static fn GetActiveSettings() -> __il::Gc<crate::UnityEngine::LightingSettings>;
            static fn GetActiveSettings_Injected() -> crate::System::IntPtr;
            static fn Internal_Create(_cordl_self: __il::Gc<crate::UnityEngine::LightingSettings>);
            inst fn LightingSettingsDontStripMe();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_bakedGI() -> bool;
            static fn get_bakedGI_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_realtimeEnvironmentLighting() -> bool;
            static fn get_realtimeEnvironmentLighting_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_realtimeGI() -> bool;
            static fn get_realtimeGI_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_usingShadowmask() -> bool;
            static fn get_usingShadowmask_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn set_bakedGI(value: bool);
            static fn set_bakedGI_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_realtimeEnvironmentLighting(value: bool);
            static fn set_realtimeEnvironmentLighting_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_realtimeGI(value: bool);
            static fn set_realtimeGI_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_usingShadowmask(value: bool);
            static fn set_usingShadowmask_Injected(_unity_self: crate::System::IntPtr, value: bool);
        }
    }
}
