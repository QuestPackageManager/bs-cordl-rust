use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugDisplaySettingsHDROutput")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplaySettingsHDROutput", feature = "UnityEngine+Rendering+DebugDisplaySettingsHDROutput")]
    class DebugDisplaySettingsHDROutput: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+DebugDisplaySettingsHDROutput+Strings")]
            pub Strings = crate::UnityEngine::Rendering::DebugDisplaySettingsHDROutput_Strings;
        }
        methods {
            static fn CreateHDROuputDisplayTable() -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Table>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugDisplaySettingsHDROutput+Strings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplaySettingsHDROutput/Strings", feature = "UnityEngine+Rendering+DebugDisplaySettingsHDROutput+Strings")]
    class DebugDisplaySettingsHDROutput_Strings: __il::Il2CppObject {}
}
