use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithPartyUnderCurrentParty")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithPartyUnderCurrentParty", feature = "Oculus+Platform+MessageWithPartyUnderCurrentParty")]
    class MessageWithPartyUnderCurrentParty: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::Party>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::Party>;
            virtual(54) fn GetParty() -> __il::Gc<crate::Oculus::Platform::Models::Party>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
