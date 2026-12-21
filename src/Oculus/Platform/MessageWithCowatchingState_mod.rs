use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithCowatchingState")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithCowatchingState", feature = "Oculus+Platform+MessageWithCowatchingState")]
    class MessageWithCowatchingState: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::CowatchingState>> {
        methods {
            virtual(26) fn GetCowatchingState() -> __il::Gc<crate::Oculus::Platform::Models::CowatchingState>;
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::CowatchingState>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
