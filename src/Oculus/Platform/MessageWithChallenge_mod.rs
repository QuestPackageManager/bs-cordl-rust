use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithChallenge")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithChallenge", feature = "Oculus+Platform+MessageWithChallenge")]
    class MessageWithChallenge: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::Challenge>> {
        methods {
            virtual(23) fn GetChallenge() -> __il::Gc<crate::Oculus::Platform::Models::Challenge>;
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::Challenge>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
