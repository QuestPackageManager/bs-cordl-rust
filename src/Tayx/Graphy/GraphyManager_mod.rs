use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+GraphyManager")]
cordl_type! {
    #[il2cpp("Tayx.Graphy", "GraphyManager", feature = "Tayx+Graphy+GraphyManager")]
    class GraphyManager: crate::Tayx::Graphy::Utils::G_Singleton_1<__il::Gc<crate::Tayx::Graphy::GraphyManager>>, marker = UnityObject {
        fields {
            pub m_graphyMode: crate::Tayx::Graphy::GraphyManager_Mode,
            pub m_enableOnStartup: bool,
            pub m_keepAlive: bool,
            pub m_background: bool,
            pub m_backgroundColor: crate::UnityEngine::Color,
            pub m_enableHotkeys: bool,
            pub m_toggleModeKeyCode: crate::UnityEngine::InputSystem::Key,
            pub m_toggleModeCtrl: bool,
            pub m_toggleModeAlt: bool,
            pub m_toggleActiveKeyCode: crate::UnityEngine::InputSystem::Key,
            pub m_toggleActiveCtrl: bool,
            pub m_toggleActiveAlt: bool,
            pub m_graphModulePosition: crate::Tayx::Graphy::GraphyManager_ModulePosition,
            pub m_fpsModuleState: crate::Tayx::Graphy::GraphyManager_ModuleState,
            pub m_goodFpsColor: crate::UnityEngine::Color,
            pub m_goodFpsThreshold: i32,
            pub m_cautionFpsColor: crate::UnityEngine::Color,
            pub m_cautionFpsThreshold: i32,
            pub m_criticalFpsColor: crate::UnityEngine::Color,
            pub m_fpsGraphResolution: i32,
            pub m_fpsTextUpdateRate: i32,
            pub m_ramModuleState: crate::Tayx::Graphy::GraphyManager_ModuleState,
            pub m_allocatedRamColor: crate::UnityEngine::Color,
            pub m_reservedRamColor: crate::UnityEngine::Color,
            pub m_monoRamColor: crate::UnityEngine::Color,
            pub m_ramGraphResolution: i32,
            pub m_ramTextUpdateRate: i32,
            pub m_audioModuleState: crate::Tayx::Graphy::GraphyManager_ModuleState,
            pub m_findAudioListenerInCameraIfNull: crate::Tayx::Graphy::GraphyManager_LookForAudioListener,
            pub m_audioListener: __il::Gc<crate::UnityEngine::AudioListener>,
            pub m_audioGraphColor: crate::UnityEngine::Color,
            pub m_audioGraphResolution: i32,
            pub m_audioTextUpdateRate: i32,
            pub m_FFTWindow: crate::UnityEngine::FFTWindow,
            pub m_spectrumSize: i32,
            pub m_advancedModulePosition: crate::Tayx::Graphy::GraphyManager_ModulePosition,
            pub m_advancedModuleState: crate::Tayx::Graphy::GraphyManager_ModuleState,
            pub m_initialized: bool,
            pub m_active: bool,
            pub m_focused: bool,
            pub m_fpsManager: __il::Gc<crate::Tayx::Graphy::Fps::G_FpsManager>,
            pub m_ramManager: __il::Gc<crate::Tayx::Graphy::Ram::G_RamManager>,
            pub m_audioManager: __il::Gc<crate::Tayx::Graphy::Audio::G_AudioManager>,
            pub m_advancedData: __il::Gc<crate::Tayx::Graphy::Advanced::G_AdvancedData>,
            pub m_fpsMonitor: __il::Gc<crate::Tayx::Graphy::Fps::G_FpsMonitor>,
            pub m_ramMonitor: __il::Gc<crate::Tayx::Graphy::Ram::G_RamMonitor>,
            pub m_audioMonitor: __il::Gc<crate::Tayx::Graphy::Audio::G_AudioMonitor>,
            pub m_modulePresetState: crate::Tayx::Graphy::GraphyManager_ModulePreset,
        }
        types {
            #[cfg(feature = "Tayx+Graphy+GraphyManager+LookForAudioListener")]
            pub LookForAudioListener = crate::Tayx::Graphy::GraphyManager_LookForAudioListener;
            #[cfg(feature = "Tayx+Graphy+GraphyManager+Mode")]
            pub Mode = crate::Tayx::Graphy::GraphyManager_Mode;
            #[cfg(feature = "Tayx+Graphy+GraphyManager+ModulePosition")]
            pub ModulePosition = crate::Tayx::Graphy::GraphyManager_ModulePosition;
            #[cfg(feature = "Tayx+Graphy+GraphyManager+ModulePreset")]
            pub ModulePreset = crate::Tayx::Graphy::GraphyManager_ModulePreset;
            #[cfg(feature = "Tayx+Graphy+GraphyManager+ModuleState")]
            pub ModuleState = crate::Tayx::Graphy::GraphyManager_ModuleState;
            #[cfg(feature = "Tayx+Graphy+GraphyManager+ModuleType")]
            pub ModuleType = crate::Tayx::Graphy::GraphyManager_ModuleType;
        }
        methods {
            inst fn CheckFor1KeyPress(key: crate::UnityEngine::InputSystem::Key) -> bool;
            inst fn CheckFor2KeyPress(key1: crate::UnityEngine::InputSystem::Key, key2: crate::UnityEngine::InputSystem::Key) -> bool;
            inst fn CheckFor3KeyPress(key1: crate::UnityEngine::InputSystem::Key, key2: crate::UnityEngine::InputSystem::Key, key3: crate::UnityEngine::InputSystem::Key) -> bool;
            inst fn CheckForHotkeyPresses();
            inst fn Disable();
            inst fn Enable();
            inst fn Init();
            ctor fn New();
            inst fn OnApplicationFocus(isFocused: bool);
            inst fn OnDestroy();
            inst fn RefreshAllParameters();
            inst fn SetModuleMode(moduleType: crate::Tayx::Graphy::GraphyManager_ModuleType, moduleState: crate::Tayx::Graphy::GraphyManager_ModuleState);
            inst fn SetModulePosition(moduleType: crate::Tayx::Graphy::GraphyManager_ModuleType, modulePosition: crate::Tayx::Graphy::GraphyManager_ModulePosition);
            inst fn SetPreset(modulePreset: crate::Tayx::Graphy::GraphyManager_ModulePreset);
            inst fn Start();
            inst fn ToggleActive();
            inst fn ToggleModes();
            inst fn Update();
            inst fn UpdateAllParameters();
            inst fn _ctor() = ".ctor";
            inst fn get_AdvancedModulePosition() -> crate::Tayx::Graphy::GraphyManager_ModulePosition;
            inst fn get_AdvancedModuleState() -> crate::Tayx::Graphy::GraphyManager_ModuleState;
            inst fn get_AllocatedRam() -> f32;
            inst fn get_AllocatedRamColor() -> crate::UnityEngine::Color;
            inst fn get_AudioGraphColor() -> crate::UnityEngine::Color;
            inst fn get_AudioGraphResolution() -> i32;
            inst fn get_AudioListener() -> __il::Gc<crate::UnityEngine::AudioListener>;
            inst fn get_AudioModuleState() -> crate::Tayx::Graphy::GraphyManager_ModuleState;
            inst fn get_AudioTextUpdateRate() -> i32;
            inst fn get_AverageFPS() -> f32;
            inst fn get_Background() -> bool;
            inst fn get_BackgroundColor() -> crate::UnityEngine::Color;
            inst fn get_CautionFPSColor() -> crate::UnityEngine::Color;
            inst fn get_CautionFPSThreshold() -> i32;
            inst fn get_CriticalFPSColor() -> crate::UnityEngine::Color;
            inst fn get_CurrentFPS() -> f32;
            inst fn get_EnableOnStartup() -> bool;
            inst fn get_FftWindow() -> crate::UnityEngine::FFTWindow;
            inst fn get_FindAudioListenerInCameraIfNull() -> crate::Tayx::Graphy::GraphyManager_LookForAudioListener;
            inst fn get_FpsGraphResolution() -> i32;
            inst fn get_FpsModuleState() -> crate::Tayx::Graphy::GraphyManager_ModuleState;
            inst fn get_FpsTextUpdateRate() -> i32;
            inst fn get_GoodFPSColor() -> crate::UnityEngine::Color;
            inst fn get_GoodFPSThreshold() -> i32;
            inst fn get_GraphModulePosition() -> crate::Tayx::Graphy::GraphyManager_ModulePosition;
            inst fn get_GraphyMode() -> crate::Tayx::Graphy::GraphyManager_Mode;
            inst fn get_KeepAlive() -> bool;
            inst fn get_MaxDB() -> f32;
            inst fn get_MaxFPS() -> f32;
            inst fn get_MinFPS() -> f32;
            inst fn get_MonoRam() -> f32;
            inst fn get_MonoRamColor() -> crate::UnityEngine::Color;
            inst fn get_RamGraphResolution() -> i32;
            inst fn get_RamModuleState() -> crate::Tayx::Graphy::GraphyManager_ModuleState;
            inst fn get_RamTextUpdateRate() -> i32;
            inst fn get_ReservedRam() -> f32;
            inst fn get_ReservedRamColor() -> crate::UnityEngine::Color;
            inst fn get_Spectrum() -> __il::Gc<__il::Il2CppArray<f32>>;
            inst fn get_SpectrumSize() -> i32;
            inst fn set_AdvancedModulePosition(value: crate::Tayx::Graphy::GraphyManager_ModulePosition);
            inst fn set_AdvancedModuleState(value: crate::Tayx::Graphy::GraphyManager_ModuleState);
            inst fn set_AllocatedRamColor(value: crate::UnityEngine::Color);
            inst fn set_AudioGraphColor(value: crate::UnityEngine::Color);
            inst fn set_AudioGraphResolution(value: i32);
            inst fn set_AudioListener(value: __il::Gc<crate::UnityEngine::AudioListener>);
            inst fn set_AudioModuleState(value: crate::Tayx::Graphy::GraphyManager_ModuleState);
            inst fn set_AudioTextUpdateRate(value: i32);
            inst fn set_Background(value: bool);
            inst fn set_BackgroundColor(value: crate::UnityEngine::Color);
            inst fn set_CautionFPSColor(value: crate::UnityEngine::Color);
            inst fn set_CautionFPSThreshold(value: i32);
            inst fn set_CriticalFPSColor(value: crate::UnityEngine::Color);
            inst fn set_FftWindow(value: crate::UnityEngine::FFTWindow);
            inst fn set_FindAudioListenerInCameraIfNull(value: crate::Tayx::Graphy::GraphyManager_LookForAudioListener);
            inst fn set_FpsGraphResolution(value: i32);
            inst fn set_FpsModuleState(value: crate::Tayx::Graphy::GraphyManager_ModuleState);
            inst fn set_FpsTextUpdateRate(value: i32);
            inst fn set_GoodFPSColor(value: crate::UnityEngine::Color);
            inst fn set_GoodFPSThreshold(value: i32);
            inst fn set_GraphModulePosition(value: crate::Tayx::Graphy::GraphyManager_ModulePosition);
            inst fn set_GraphyMode(value: crate::Tayx::Graphy::GraphyManager_Mode);
            inst fn set_MonoRamColor(value: crate::UnityEngine::Color);
            inst fn set_RamGraphResolution(value: i32);
            inst fn set_RamModuleState(value: crate::Tayx::Graphy::GraphyManager_ModuleState);
            inst fn set_RamTextUpdateRate(value: i32);
            inst fn set_ReservedRamColor(value: crate::UnityEngine::Color);
            inst fn set_SpectrumSize(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_Tayx+Graphy+GraphyManager+LookForAudioListener")]
cordl_type! {
    #[il2cpp("Tayx.Graphy", "GraphyManager/LookForAudioListener")]
    enum GraphyManager_LookForAudioListener: i32 {
        ALWAYS = 0i32,
        NEVER = 2i32,
        ON_SCENE_LOAD = 1i32,
    }
}
#[cfg(feature = "cordl_class_Tayx+Graphy+GraphyManager+Mode")]
cordl_type! {
    #[il2cpp("Tayx.Graphy", "GraphyManager/Mode")]
    enum GraphyManager_Mode: i32 {
        FULL = 0i32,
        LIGHT = 1i32,
    }
}
#[cfg(feature = "cordl_class_Tayx+Graphy+GraphyManager+ModulePosition")]
cordl_type! {
    #[il2cpp("Tayx.Graphy", "GraphyManager/ModulePosition")]
    enum GraphyManager_ModulePosition: i32 {
        BOTTOM_LEFT = 3i32,
        BOTTOM_RIGHT = 2i32,
        FREE = 4i32,
        TOP_LEFT = 1i32,
        TOP_RIGHT = 0i32,
    }
}
#[cfg(feature = "cordl_class_Tayx+Graphy+GraphyManager+ModulePreset")]
cordl_type! {
    #[il2cpp("Tayx.Graphy", "GraphyManager/ModulePreset")]
    enum GraphyManager_ModulePreset: i32 {
        FPS_BASIC = 0i32,
        FPS_BASIC_ADVANCED_FULL = 11i32,
        FPS_FULL = 2i32,
        FPS_FULL_RAM_FULL = 5i32,
        FPS_FULL_RAM_FULL_AUDIO_FULL = 9i32,
        FPS_FULL_RAM_FULL_AUDIO_FULL_ADVANCED_FULL = 10i32,
        FPS_FULL_RAM_FULL_AUDIO_TEXT = 8i32,
        FPS_FULL_RAM_TEXT = 4i32,
        FPS_FULL_RAM_TEXT_AUDIO_TEXT = 7i32,
        FPS_TEXT = 1i32,
        FPS_TEXT_RAM_TEXT = 3i32,
        FPS_TEXT_RAM_TEXT_AUDIO_TEXT = 6i32,
    }
}
#[cfg(feature = "cordl_class_Tayx+Graphy+GraphyManager+ModuleState")]
cordl_type! {
    #[il2cpp("Tayx.Graphy", "GraphyManager/ModuleState")]
    enum GraphyManager_ModuleState: i32 {
        BACKGROUND = 3i32,
        BASIC = 2i32,
        FULL = 0i32,
        OFF = 4i32,
        TEXT = 1i32,
    }
}
#[cfg(feature = "cordl_class_Tayx+Graphy+GraphyManager+ModuleType")]
cordl_type! {
    #[il2cpp("Tayx.Graphy", "GraphyManager/ModuleType")]
    enum GraphyManager_ModuleType: i32 {
        ADVANCED = 3i32,
        AUDIO = 2i32,
        FPS = 0i32,
        RAM = 1i32,
    }
}
