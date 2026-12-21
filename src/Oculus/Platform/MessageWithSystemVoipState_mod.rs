use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithSystemVoipState")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithSystemVoipState", feature = "Oculus+Platform+MessageWithSystemVoipState")]
    class MessageWithSystemVoipState: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::SystemVoipState>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::SystemVoipState>;
            virtual(67) fn GetSystemVoipState() -> __il::Gc<crate::Oculus::Platform::Models::SystemVoipState>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
