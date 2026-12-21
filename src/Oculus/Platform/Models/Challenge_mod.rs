use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+Challenge")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "Challenge", feature = "Oculus+Platform+Models+Challenge")]
    class Challenge: __il::Il2CppObject {
        fields {
            pub CreationType: crate::Oculus::Platform::ChallengeCreationType,
            pub Description: __il::Gc<__il::Il2CppString>,
            pub EndDate: crate::System::DateTime,
            pub _cordl_ID: u64,
            pub InvitedUsersOptional: __il::Gc<crate::Oculus::Platform::Models::UserList>,
            pub InvitedUsers: __il::Gc<crate::Oculus::Platform::Models::UserList>,
            pub Leaderboard: __il::Gc<crate::Oculus::Platform::Models::Leaderboard>,
            pub ParticipantsOptional: __il::Gc<crate::Oculus::Platform::Models::UserList>,
            pub Participants: __il::Gc<crate::Oculus::Platform::Models::UserList>,
            pub StartDate: crate::System::DateTime,
            pub Title: __il::Gc<__il::Il2CppString>,
            pub Visibility: crate::Oculus::Platform::ChallengeVisibility,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
