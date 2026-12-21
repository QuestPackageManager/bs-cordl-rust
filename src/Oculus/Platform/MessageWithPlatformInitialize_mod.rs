use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithPlatformInitialize")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithPlatformInitialize", feature = "Oculus+Platform+MessageWithPlatformInitialize")]
    class MessageWithPlatformInitialize: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::PlatformInitialize>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::PlatformInitialize>;
            virtual(6) fn GetPlatformInitialize() -> __il::Gc<crate::Oculus::Platform::Models::PlatformInitialize>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
