use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IBeatmapLevelData")]
cordl_type! {
    #[il2cpp("", "IBeatmapLevelData", feature = "IBeatmapLevelData")]
    interface IBeatmapLevelData, contract = IBeatmapLevelData_Methods {
        methods {
            virtual(8) fn ContainsBeatmapData(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> bool;
            virtual(5) fn GetAudioDataString() -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn GetAudioDataStringAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            virtual(6) fn GetBeatmapString(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn GetBeatmapStringAsync(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            virtual(7) fn GetLightshowString(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<__il::Il2CppString>;
            virtual(4) fn GetLightshowStringAsync(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            virtual(1) fn get_name() -> __il::Gc<__il::Il2CppString>;
            virtual(0) fn get_version() -> i32;
        }
    }
}
