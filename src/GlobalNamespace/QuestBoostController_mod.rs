use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_QuestBoostController")]
cordl_type! {
    #[il2cpp("", "QuestBoostController", feature = "QuestBoostController")]
    class QuestBoostController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IPerformanceBoostController,
        }
        fields {
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
            pub _boostEnabled: bool,
            pub _boostRequested: bool,
            pub _boostTime: f32,
            pub _frameTimeHistory: __il::Gc<__il::Il2CppArray<f64>>,
            pub _frameTimeHistoryIndex: i32,
            pub currentCPUPerformanceLevel: crate::GlobalNamespace::OVRPlugin_ProcessorPerformanceLevel,
            pub currentGPUPerformanceLevel: crate::GlobalNamespace::OVRPlugin_ProcessorPerformanceLevel,
        }
        types {
            #[cfg(feature = "QuestBoostController+BoostModeReason")]
            pub BoostModeReason = crate::GlobalNamespace::QuestBoostController_BoostModeReason;
        }
        methods {
            inst fn AskForBoost();
            inst fn Awake();
            inst fn EnableBoost(boostModeReason: crate::GlobalNamespace::QuestBoostController_BoostModeReason);
            inst fn GetMaxFrameTimeInHistory() -> f64;
            ctor fn New();
            inst fn Update();
            inst fn UpdateFrameTimeHistory();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_QuestBoostController+BoostModeReason")]
cordl_type! {
    #[il2cpp("", "QuestBoostController/BoostModeReason")]
    enum QuestBoostController_BoostModeReason: i32 {
        DontBoost = 0i32,
        FrameTimeThreshold = 8i32,
        Loading = 4i32,
        Requested = 16i32,
        StartupWindow = 2i32,
    }
}
