use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithUserList")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithUserList", feature = "Oculus+Platform+MessageWithUserList")]
    class MessageWithUserList: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::UserList>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::UserList>;
            virtual(71) fn GetUserList() -> __il::Gc<crate::Oculus::Platform::Models::UserList>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
