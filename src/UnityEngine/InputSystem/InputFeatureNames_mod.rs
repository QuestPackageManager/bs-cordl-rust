use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputFeatureNames")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputFeatureNames", feature = "UnityEngine+InputSystem+InputFeatureNames")]
    class InputFeatureNames: __il::Il2CppObject {
        consts {
            kDisableUnityRemoteSupport: &'static str = "DISABLE_UNITY_REMOTE_SUPPORT";
            kParanoidReadValueCachingChecks: &'static str = "PARANOID_READ_VALUE_CACHING_CHECKS";
            kRunPlayerUpdatesInEditMode: &'static str = "RUN_PLAYER_UPDATES_IN_EDIT_MODE";
            kUseIMGUIEditorForAssets: &'static str = "USE_IMGUI_EDITOR_FOR_ASSETS";
            kUseOptimizedControls: &'static str = "USE_OPTIMIZED_CONTROLS";
            kUseReadValueCaching: &'static str = "USE_READ_VALUE_CACHING";
        }
    }
}
