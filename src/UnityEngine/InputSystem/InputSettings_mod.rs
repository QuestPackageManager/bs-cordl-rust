use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputSettings", feature = "UnityEngine+InputSystem+InputSettings")]
    class InputSettings: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub m_SupportedDevices: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_UpdateMode: crate::UnityEngine::InputSystem::InputSettings_UpdateMode,
            pub m_ScrollDeltaBehavior: crate::UnityEngine::InputSystem::InputSettings_ScrollDeltaBehavior,
            pub m_MaxEventBytesPerUpdate: i32,
            pub m_MaxQueuedEventsPerUpdate: i32,
            pub m_CompensateForScreenOrientation: bool,
            pub m_BackgroundBehavior: crate::UnityEngine::InputSystem::InputSettings_BackgroundBehavior,
            pub m_EditorInputBehaviorInPlayMode: crate::UnityEngine::InputSystem::InputSettings_EditorInputBehaviorInPlayMode,
            pub m_InputActionPropertyDrawerMode: crate::UnityEngine::InputSystem::InputSettings_InputActionPropertyDrawerMode,
            pub m_DefaultDeadzoneMin: f32,
            pub m_DefaultDeadzoneMax: f32,
            pub m_DefaultButtonPressPoint: f32,
            pub m_ButtonReleaseThreshold: f32,
            pub m_DefaultTapTime: f32,
            pub m_DefaultSlowTapTime: f32,
            pub m_DefaultHoldTime: f32,
            pub m_TapRadius: f32,
            pub m_MultiTapDelayTime: f32,
            pub m_DisableRedundantEventsMerging: bool,
            pub m_ShortcutKeysConsumeInputs: bool,
            pub m_FeatureFlags: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
        }
        consts {
            s_OldUnsupportedFixedAndDynamicUpdateSetting: i32 = 0i32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputSettings+BackgroundBehavior")]
            pub BackgroundBehavior = crate::UnityEngine::InputSystem::InputSettings_BackgroundBehavior;
            #[cfg(feature = "UnityEngine+InputSystem+InputSettings+EditorInputBehaviorInPlayMode")]
            pub EditorInputBehaviorInPlayMode = crate::UnityEngine::InputSystem::InputSettings_EditorInputBehaviorInPlayMode;
            #[cfg(feature = "UnityEngine+InputSystem+InputSettings+InputActionPropertyDrawerMode")]
            pub InputActionPropertyDrawerMode = crate::UnityEngine::InputSystem::InputSettings_InputActionPropertyDrawerMode;
            #[cfg(feature = "UnityEngine+InputSystem+InputSettings+ScrollDeltaBehavior")]
            pub ScrollDeltaBehavior = crate::UnityEngine::InputSystem::InputSettings_ScrollDeltaBehavior;
            #[cfg(feature = "UnityEngine+InputSystem+InputSettings+UpdateMode")]
            pub UpdateMode = crate::UnityEngine::InputSystem::InputSettings_UpdateMode;
        }
        methods {
            static fn AreEqual(a: __il::Gc<crate::UnityEngine::InputSystem::InputSettings>, b: __il::Gc<crate::UnityEngine::InputSystem::InputSettings>) -> bool;
            static fn CompareFeatureFlag(a: __il::Gc<crate::UnityEngine::InputSystem::InputSettings>, b: __il::Gc<crate::UnityEngine::InputSystem::InputSettings>, featureName: __il::Gc<__il::Il2CppString>) -> bool;
            static fn CompareFloats(a: f32, b: f32) -> bool;
            static fn CompareSets<T>(a: crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<T>, b: crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<T>) -> bool;
            inst fn IsFeatureEnabled(featureName: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New();
            inst fn OnChange();
            inst fn SetInternalFeatureFlag(featureName: __il::Gc<__il::Il2CppString>, enabled: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_backgroundBehavior() -> crate::UnityEngine::InputSystem::InputSettings_BackgroundBehavior;
            inst fn get_buttonReleaseThreshold() -> f32;
            inst fn get_compensateForScreenOrientation() -> bool;
            inst fn get_defaultButtonPressPoint() -> f32;
            inst fn get_defaultDeadzoneMax() -> f32;
            inst fn get_defaultDeadzoneMin() -> f32;
            inst fn get_defaultHoldTime() -> f32;
            inst fn get_defaultSlowTapTime() -> f32;
            inst fn get_defaultTapTime() -> f32;
            inst fn get_disableRedundantEventsMerging() -> bool;
            inst fn get_editorInputBehaviorInPlayMode() -> crate::UnityEngine::InputSystem::InputSettings_EditorInputBehaviorInPlayMode;
            inst fn get_filterNoiseOnCurrent() -> bool;
            inst fn get_inputActionPropertyDrawerMode() -> crate::UnityEngine::InputSystem::InputSettings_InputActionPropertyDrawerMode;
            inst fn get_maxEventBytesPerUpdate() -> i32;
            inst fn get_maxQueuedEventsPerUpdate() -> i32;
            inst fn get_multiTapDelayTime() -> f32;
            inst fn get_scrollDeltaBehavior() -> crate::UnityEngine::InputSystem::InputSettings_ScrollDeltaBehavior;
            inst fn get_shortcutKeysConsumeInput() -> bool;
            inst fn get_supportedDevices() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<__il::Il2CppString>>;
            inst fn get_tapRadius() -> f32;
            inst fn get_updateMode() -> crate::UnityEngine::InputSystem::InputSettings_UpdateMode;
            inst fn set_backgroundBehavior(value: crate::UnityEngine::InputSystem::InputSettings_BackgroundBehavior);
            inst fn set_buttonReleaseThreshold(value: f32);
            inst fn set_compensateForScreenOrientation(value: bool);
            inst fn set_defaultButtonPressPoint(value: f32);
            inst fn set_defaultDeadzoneMax(value: f32);
            inst fn set_defaultDeadzoneMin(value: f32);
            inst fn set_defaultHoldTime(value: f32);
            inst fn set_defaultSlowTapTime(value: f32);
            inst fn set_defaultTapTime(value: f32);
            inst fn set_disableRedundantEventsMerging(value: bool);
            inst fn set_editorInputBehaviorInPlayMode(value: crate::UnityEngine::InputSystem::InputSettings_EditorInputBehaviorInPlayMode);
            inst fn set_filterNoiseOnCurrent(value: bool);
            inst fn set_inputActionPropertyDrawerMode(value: crate::UnityEngine::InputSystem::InputSettings_InputActionPropertyDrawerMode);
            inst fn set_maxEventBytesPerUpdate(value: i32);
            inst fn set_maxQueuedEventsPerUpdate(value: i32);
            inst fn set_multiTapDelayTime(value: f32);
            inst fn set_scrollDeltaBehavior(value: crate::UnityEngine::InputSystem::InputSettings_ScrollDeltaBehavior);
            inst fn set_shortcutKeysConsumeInput(value: bool);
            inst fn set_supportedDevices(value: crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<__il::Il2CppString>>);
            inst fn set_tapRadius(value: f32);
            inst fn set_updateMode(value: crate::UnityEngine::InputSystem::InputSettings_UpdateMode);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputSettings+BackgroundBehavior")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputSettings/BackgroundBehavior")]
    enum InputSettings_BackgroundBehavior: i32 {
        IgnoreFocus = 2i32,
        ResetAndDisableAllDevices = 1i32,
        ResetAndDisableNonBackgroundDevices = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputSettings+EditorInputBehaviorInPlayMode")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputSettings/EditorInputBehaviorInPlayMode")]
    enum InputSettings_EditorInputBehaviorInPlayMode: i32 {
        AllDeviceInputAlwaysGoesToGameView = 2i32,
        AllDevicesRespectGameViewFocus = 1i32,
        PointersAndKeyboardsRespectGameViewFocus = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputSettings+InputActionPropertyDrawerMode")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputSettings/InputActionPropertyDrawerMode")]
    enum InputSettings_InputActionPropertyDrawerMode: i32 {
        Compact = 0i32,
        MultilineBoth = 2i32,
        MultilineEffective = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputSettings+ScrollDeltaBehavior")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputSettings/ScrollDeltaBehavior")]
    enum InputSettings_ScrollDeltaBehavior: i32 {
        KeepPlatformSpecificInputRange = 1i32,
        UniformAcrossAllPlatforms = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputSettings+UpdateMode")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputSettings/UpdateMode")]
    enum InputSettings_UpdateMode: i32 {
        ProcessEventsInDynamicUpdate = 1i32,
        ProcessEventsInFixedUpdate = 2i32,
        ProcessEventsManually = 3i32,
    }
}
