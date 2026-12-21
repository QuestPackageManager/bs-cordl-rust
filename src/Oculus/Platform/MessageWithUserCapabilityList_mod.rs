use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithUserCapabilityList")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithUserCapabilityList", feature = "Oculus+Platform+MessageWithUserCapabilityList")]
    class MessageWithUserCapabilityList: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::UserCapabilityList>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::UserCapabilityList>;
            virtual(70) fn GetUserCapabilityList() -> __il::Gc<crate::Oculus::Platform::Models::UserCapabilityList>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
