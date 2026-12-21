use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithApplicationVersion")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithApplicationVersion", feature = "Oculus+Platform+MessageWithApplicationVersion")]
    class MessageWithApplicationVersion: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::ApplicationVersion>> {
        methods {
            virtual(14) fn GetApplicationVersion() -> __il::Gc<crate::Oculus::Platform::Models::ApplicationVersion>;
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::ApplicationVersion>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
