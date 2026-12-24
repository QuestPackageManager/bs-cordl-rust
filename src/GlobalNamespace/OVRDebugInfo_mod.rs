use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRDebugInfo")]
cordl_type! {
    #[il2cpp("", "OVRDebugInfo", feature = "OVRDebugInfo")]
    class OVRDebugInfo: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub debugUIManager: __il::Gc<crate::UnityEngine::GameObject>,
            pub debugUIObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub riftPresent: __il::Gc<crate::UnityEngine::GameObject>,
            pub fps: __il::Gc<crate::UnityEngine::GameObject>,
            pub ipd: __il::Gc<crate::UnityEngine::GameObject>,
            pub fov: __il::Gc<crate::UnityEngine::GameObject>,
            pub height: __il::Gc<crate::UnityEngine::GameObject>,
            pub depth: __il::Gc<crate::UnityEngine::GameObject>,
            pub resolutionEyeTexture: __il::Gc<crate::UnityEngine::GameObject>,
            pub latencies: __il::Gc<crate::UnityEngine::GameObject>,
            pub texts: __il::Gc<crate::UnityEngine::GameObject>,
            pub strRiftPresent: __il::Gc<__il::Il2CppString>,
            pub strFPS: __il::Gc<__il::Il2CppString>,
            pub strIPD: __il::Gc<__il::Il2CppString>,
            pub strFOV: __il::Gc<__il::Il2CppString>,
            pub strHeight: __il::Gc<__il::Il2CppString>,
            pub strDepth: __il::Gc<__il::Il2CppString>,
            pub strResolutionEyeTexture: __il::Gc<__il::Il2CppString>,
            pub strLatencies: __il::Gc<__il::Il2CppString>,
            pub updateInterval: f32,
            pub accum: f32,
            pub frames: i32,
            pub timeLeft: f32,
            pub initUIComponent: bool,
            pub isInited: bool,
            pub offsetY: f32,
            pub riftPresentTimeout: f32,
            pub showVRVars: bool,
        }
        methods {
            inst fn Awake();
            inst fn ComponentComposition(GO: __il::Gc<crate::UnityEngine::GameObject>) -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn InitUIComponents();
            ctor fn New();
            inst fn OnDestroy();
            inst fn RiftPresentGUI(guiMainOBj: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn Update();
            inst fn UpdateDeviceDetection();
            inst fn UpdateEyeDepthOffset();
            inst fn UpdateEyeHeightOffset();
            inst fn UpdateFOV();
            inst fn UpdateFPS();
            inst fn UpdateIPD();
            inst fn UpdateLatencyValues();
            inst fn UpdateResolutionEyeTexture();
            inst fn UpdateStrings();
            inst fn UpdateVariable();
            inst fn VariableObjectManager(gameObject: __il::Gc<crate::UnityEngine::GameObject>, name: __il::Gc<__il::Il2CppString>, posY: f32, str: __il::Gc<__il::Il2CppString>, fontSize: i32) -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn _ctor() = ".ctor";
        }
    }
}
