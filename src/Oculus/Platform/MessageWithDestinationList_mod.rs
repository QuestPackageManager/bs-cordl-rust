use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithDestinationList")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithDestinationList", feature = "Oculus+Platform+MessageWithDestinationList")]
    class MessageWithDestinationList: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::DestinationList>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::DestinationList>;
            virtual(29) fn GetDestinationList() -> __il::Gc<crate::Oculus::Platform::Models::DestinationList>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
