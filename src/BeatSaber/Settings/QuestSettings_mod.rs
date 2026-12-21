use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Settings+QuestSettings")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "QuestSettings", feature = "BeatSaber+Settings+QuestSettings")]
    struct QuestSettings {
        fields {
            pub cpuLevel: crate::BeatSaber::Settings::QuestSettings_SuggestedPerformanceLevel,
            pub gpuLevel: crate::BeatSaber::Settings::QuestSettings_SuggestedPerformanceLevel,
            pub foveatedRenderingMenu: crate::BeatSaber::Settings::QuestSettings_FoveatedRenderingLevel,
            pub foveatedRenderingGameplay: crate::BeatSaber::Settings::QuestSettings_FoveatedRenderingLevel,
            pub eyeTrackedFoveatedRendering: bool,
            pub dynamicFoveatedRendering: bool,
        }
        types {
            #[cfg(feature = "BeatSaber+Settings+QuestSettings+FoveatedRenderingLevel")]
            pub FoveatedRenderingLevel = crate::BeatSaber::Settings::QuestSettings_FoveatedRenderingLevel;
            #[cfg(feature = "BeatSaber+Settings+QuestSettings+SuggestedPerformanceLevel")]
            pub SuggestedPerformanceLevel = crate::BeatSaber::Settings::QuestSettings_SuggestedPerformanceLevel;
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+QuestSettings+FoveatedRenderingLevel")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "QuestSettings/FoveatedRenderingLevel")]
    enum QuestSettings_FoveatedRenderingLevel: i32 {
        High = 3i32,
        HighTop = 4i32,
        Low = 1i32,
        Medium = 2i32,
        Off = 0i32,
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+QuestSettings+SuggestedPerformanceLevel")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "QuestSettings/SuggestedPerformanceLevel")]
    enum QuestSettings_SuggestedPerformanceLevel: i32 {
        Boost = 4i32,
        Default = 0i32,
        PowerSavings = 1i32,
        SustainedHigh = 3i32,
        SustainedLow = 2i32,
    }
}
