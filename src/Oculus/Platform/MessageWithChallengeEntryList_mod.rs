use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithChallengeEntryList")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithChallengeEntryList", feature = "Oculus+Platform+MessageWithChallengeEntryList")]
    class MessageWithChallengeEntryList: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::ChallengeEntryList>> {
        methods {
            virtual(24) fn GetChallengeEntryList() -> __il::Gc<crate::Oculus::Platform::Models::ChallengeEntryList>;
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::ChallengeEntryList>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
