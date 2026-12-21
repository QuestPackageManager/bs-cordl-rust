use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithUser")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithUser", feature = "Oculus+Platform+MessageWithUser")]
    class MessageWithUser: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::User>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::User>;
            virtual(68) fn GetUser() -> __il::Gc<crate::Oculus::Platform::Models::User>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
