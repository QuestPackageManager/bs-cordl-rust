use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Settings+SettingsSnapshotCondition")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Settings", "SettingsSnapshotCondition", feature = "BeatSaber+Analytics+Settings+SettingsSnapshotCondition")]
    class SettingsSnapshotCondition: __il::Il2CppObject {
        fields {
            pub _todayInDays: i32,
        }
        consts {
            kDayKey: &'static str = "SettingsAnalytics.SnapshotDay";
            kHashKey: &'static str = "SettingsAnalytics.SnapshotHash";
            kMaxDaysBetweenSnapshots: i32 = 30i32;
            kNeverRecordedDay: i32 = -2147483648i32;
        }
        methods {
            static fn ClearPersistedState();
            static fn ComputeHash(metrics: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, f32>>>, extraPayload: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Hash128;
            ctor fn New(todayInDays: i32);
            inst fn RecordFired(currentHash: crate::UnityEngine::Hash128);
            inst fn ShouldFire(currentHash: crate::UnityEngine::Hash128) -> bool;
            inst fn _ctor(todayInDays: i32) = ".ctor";
        }
    }
}
