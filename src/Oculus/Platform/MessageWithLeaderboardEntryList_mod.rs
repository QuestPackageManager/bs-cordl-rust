use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithLeaderboardEntryList")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithLeaderboardEntryList", feature = "Oculus+Platform+MessageWithLeaderboardEntryList")]
    class MessageWithLeaderboardEntryList: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::LeaderboardEntryList>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::LeaderboardEntryList>;
            virtual(40) fn GetLeaderboardEntryList() -> __il::Gc<crate::Oculus::Platform::Models::LeaderboardEntryList>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
