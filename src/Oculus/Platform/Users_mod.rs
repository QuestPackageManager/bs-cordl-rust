use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Users")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Users", feature = "Oculus+Platform+Users")]
    class Users: __il::Il2CppObject {
        methods {
            static fn Get(userID: u64) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::User>>>;
            static fn GetAccessToken() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<__il::Il2CppString>>>;
            static fn GetBlockedUsers() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::BlockedUserList>>>;
            static fn GetLinkedAccounts(userOptions: __il::Gc<crate::Oculus::Platform::UserOptions>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::LinkedAccountList>>>;
            static fn GetLoggedInUser() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::User>>>;
            static fn GetLoggedInUserFriends() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::UserList>>>;
            static fn GetLoggedInUserLocale() -> __il::Gc<__il::Il2CppString>;
            static fn GetLoggedInUserManagedInfo() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::User>>>;
            static fn GetNextBlockedUserListPage(list: __il::Gc<crate::Oculus::Platform::Models::BlockedUserList>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::BlockedUserList>>>;
            static fn GetNextUserCapabilityListPage(list: __il::Gc<crate::Oculus::Platform::Models::UserCapabilityList>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::UserCapabilityList>>>;
            static fn GetNextUserListPage(list: __il::Gc<crate::Oculus::Platform::Models::UserList>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::UserList>>>;
            static fn GetOrgScopedID(userID: u64) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::OrgScopedID>>>;
            static fn GetSdkAccounts() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::SdkAccountList>>>;
            static fn GetUserProof() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::UserProof>>>;
            static fn LaunchBlockFlow(userID: u64) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::LaunchBlockFlowResult>>>;
            static fn LaunchFriendRequestFlow(userID: u64) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::LaunchFriendRequestFlowResult>>>;
            static fn LaunchUnblockFlow(userID: u64) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::LaunchUnblockFlowResult>>>;
        }
    }
}
