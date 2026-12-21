use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+HDROutputSettings")]
cordl_type! {
    #[il2cpp("UnityEngine", "HDROutputSettings", feature = "UnityEngine+HDROutputSettings")]
    class HDROutputSettings: __il::Il2CppObject {
        fields {
            pub m_DisplayIndex: i32,
        }
        methods {
            static fn GetActive(displayIndex: i32) -> bool;
            static fn GetAutomaticHDRTonemapping(displayIndex: i32) -> bool;
            static fn GetAvailable(displayIndex: i32) -> bool;
            static fn GetDisplayColorGamut(displayIndex: i32) -> crate::UnityEngine::ColorGamut;
            static fn GetGraphicsFormat(displayIndex: i32) -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            static fn GetHDRModeChangeRequested(displayIndex: i32) -> bool;
            static fn GetMaxFullFrameToneMapLuminance(displayIndex: i32) -> i32;
            static fn GetMaxToneMapLuminance(displayIndex: i32) -> i32;
            static fn GetMinToneMapLuminance(displayIndex: i32) -> i32;
            static fn GetPaperWhiteNits(displayIndex: i32) -> f32;
            ctor fn New_0();
            ctor fn New_i32_1(displayIndex: i32);
            inst fn RequestHDRModeChange(enabled: bool);
            static fn RequestHDRModeChangeInternal(displayIndex: i32, enabled: bool);
            static fn SetAutomaticHDRTonemapping(displayIndex: i32, scripted: bool);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(displayIndex: i32) = ".ctor";
            inst fn get_HDRModeChangeRequested() -> bool;
            inst fn get_active() -> bool;
            inst fn get_automaticHDRTonemapping() -> bool;
            inst fn get_available() -> bool;
            inst fn get_displayColorGamut() -> crate::UnityEngine::ColorGamut;
            inst fn get_graphicsFormat() -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            static fn get_main() -> __il::Gc<crate::UnityEngine::HDROutputSettings>;
            inst fn get_maxFullFrameToneMapLuminance() -> i32;
            inst fn get_maxToneMapLuminance() -> i32;
            inst fn get_minToneMapLuminance() -> i32;
            inst fn get_paperWhiteNits() -> f32;
            inst fn set_automaticHDRTonemapping(value: bool);
        }
    }
}
