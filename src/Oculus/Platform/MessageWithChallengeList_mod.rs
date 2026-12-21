use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithChallengeList")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithChallengeList", feature = "Oculus+Platform+MessageWithChallengeList")]
    class MessageWithChallengeList: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::ChallengeList>> {
        methods {
            virtual(25) fn GetChallengeList() -> __il::Gc<crate::Oculus::Platform::Models::ChallengeList>;
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::ChallengeList>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
