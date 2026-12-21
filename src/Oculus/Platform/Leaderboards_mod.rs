use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Leaderboards")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Leaderboards", feature = "Oculus+Platform+Leaderboards")]
    class Leaderboards: __il::Il2CppObject {
        methods {
            static fn Get(leaderboardName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::LeaderboardList>>>;
            static fn GetEntries(leaderboardName: __il::Gc<__il::Il2CppString>, limit: i32, filter: crate::Oculus::Platform::LeaderboardFilterType, startAt: crate::Oculus::Platform::LeaderboardStartAt) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::LeaderboardEntryList>>>;
            static fn GetEntriesAfterRank(leaderboardName: __il::Gc<__il::Il2CppString>, limit: i32, afterRank: u64) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::LeaderboardEntryList>>>;
            static fn GetEntriesByIds(leaderboardName: __il::Gc<__il::Il2CppString>, limit: i32, startAt: crate::Oculus::Platform::LeaderboardStartAt, userIDs: __il::Gc<__il::Il2CppArray<u64>>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::LeaderboardEntryList>>>;
            static fn GetNextEntries(list: __il::Gc<crate::Oculus::Platform::Models::LeaderboardEntryList>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::LeaderboardEntryList>>>;
            static fn GetNextLeaderboardListPage(list: __il::Gc<crate::Oculus::Platform::Models::LeaderboardList>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::LeaderboardList>>>;
            static fn GetPreviousEntries(list: __il::Gc<crate::Oculus::Platform::Models::LeaderboardEntryList>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::LeaderboardEntryList>>>;
            static fn WriteEntry(leaderboardName: __il::Gc<__il::Il2CppString>, score: i64, extraData: __il::Gc<__il::Il2CppArray<u8>>, forceUpdate: bool) -> __il::Gc<crate::Oculus::Platform::Request_1<bool>>;
            static fn WriteEntryWithSupplementaryMetric(leaderboardName: __il::Gc<__il::Il2CppString>, score: i64, supplementaryMetric: i64, extraData: __il::Gc<__il::Il2CppArray<u8>>, forceUpdate: bool) -> __il::Gc<crate::Oculus::Platform::Request_1<bool>>;
        }
    }
}
