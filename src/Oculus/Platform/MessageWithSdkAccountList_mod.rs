use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithSdkAccountList")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithSdkAccountList", feature = "Oculus+Platform+MessageWithSdkAccountList")]
    class MessageWithSdkAccountList: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::SdkAccountList>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::SdkAccountList>;
            virtual(63) fn GetSdkAccountList() -> __il::Gc<crate::Oculus::Platform::Models::SdkAccountList>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
