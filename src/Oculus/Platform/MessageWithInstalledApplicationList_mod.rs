use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithInstalledApplicationList")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithInstalledApplicationList", feature = "Oculus+Platform+MessageWithInstalledApplicationList")]
    class MessageWithInstalledApplicationList: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::InstalledApplicationList>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::InstalledApplicationList>;
            virtual(32) fn GetInstalledApplicationList() -> __il::Gc<crate::Oculus::Platform::Models::InstalledApplicationList>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
