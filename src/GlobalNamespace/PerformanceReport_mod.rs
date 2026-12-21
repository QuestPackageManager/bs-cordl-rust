use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PerformanceReport")]
cordl_type! {
    #[il2cpp("", "PerformanceReport", feature = "PerformanceReport")]
    class PerformanceReport: __il::Il2CppObject {
        consts {
            kDefaultFpsWindow: f32 = 1f32;
        }
        methods {
            static fn CreateReportDescriptor(timestamp: crate::System::DateTime, sceneSetupData: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>) -> __il::Gc<__il::Il2CppString>;
            static fn CreateTimestamp(timestamp: crate::System::DateTime) -> __il::Gc<__il::Il2CppString>;
            static fn ListAggregatedFps(frameDurations: __il::Gc<__il::Il2CppArray<f32>>, minWindowSize: f32) -> __il::Gc<__il::Il2CppString>;
            static fn ListFrameTimes(frameTimes: __il::Gc<__il::Il2CppArray<f32>>) -> __il::Gc<__il::Il2CppString>;
            static fn ListStat_Il2CppArray0(statList: __il::Gc<__il::Il2CppArray<f32>>) -> __il::Gc<__il::Il2CppString> = "ListStat";
            static fn ListStat_Il2CppArray1(statList: __il::Gc<__il::Il2CppArray<i64>>) -> __il::Gc<__il::Il2CppString> = "ListStat";
        }
    }
}
