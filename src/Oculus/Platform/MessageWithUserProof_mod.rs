use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithUserProof")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithUserProof", feature = "Oculus+Platform+MessageWithUserProof")]
    class MessageWithUserProof: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::UserProof>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::UserProof>;
            virtual(72) fn GetUserProof() -> __il::Gc<crate::Oculus::Platform::Models::UserProof>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
