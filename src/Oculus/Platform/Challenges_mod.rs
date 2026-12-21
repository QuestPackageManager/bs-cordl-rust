use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Challenges")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Challenges", feature = "Oculus+Platform+Challenges")]
    class Challenges: __il::Il2CppObject {
        methods {
            static fn Create(leaderboardName: __il::Gc<__il::Il2CppString>, challengeOptions: __il::Gc<crate::Oculus::Platform::ChallengeOptions>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::Challenge>>>;
            static fn DeclineInvite(challengeID: u64) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::Challenge>>>;
            static fn Delete(challengeID: u64) -> __il::Gc<crate::Oculus::Platform::Request>;
            static fn Get(challengeID: u64) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::Challenge>>>;
            static fn GetEntries(challengeID: u64, limit: i32, filter: crate::Oculus::Platform::LeaderboardFilterType, startAt: crate::Oculus::Platform::LeaderboardStartAt) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::ChallengeEntryList>>>;
            static fn GetEntriesAfterRank(challengeID: u64, limit: i32, afterRank: u64) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::ChallengeEntryList>>>;
            static fn GetEntriesByIds(challengeID: u64, limit: i32, startAt: crate::Oculus::Platform::LeaderboardStartAt, userIDs: __il::Gc<__il::Il2CppArray<u64>>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::ChallengeEntryList>>>;
            static fn GetList(challengeOptions: __il::Gc<crate::Oculus::Platform::ChallengeOptions>, limit: i32) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::ChallengeList>>>;
            static fn GetNextChallenges(list: __il::Gc<crate::Oculus::Platform::Models::ChallengeList>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::ChallengeList>>>;
            static fn GetNextEntries(list: __il::Gc<crate::Oculus::Platform::Models::ChallengeEntryList>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::ChallengeEntryList>>>;
            static fn GetPreviousChallenges(list: __il::Gc<crate::Oculus::Platform::Models::ChallengeList>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::ChallengeList>>>;
            static fn GetPreviousEntries(list: __il::Gc<crate::Oculus::Platform::Models::ChallengeEntryList>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::ChallengeEntryList>>>;
            static fn Join(challengeID: u64) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::Challenge>>>;
            static fn Leave(challengeID: u64) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::Challenge>>>;
            static fn UpdateInfo(challengeID: u64, challengeOptions: __il::Gc<crate::Oculus::Platform::ChallengeOptions>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::Challenge>>>;
        }
    }
}
