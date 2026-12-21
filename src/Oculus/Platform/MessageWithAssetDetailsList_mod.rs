use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithAssetDetailsList")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithAssetDetailsList", feature = "Oculus+Platform+MessageWithAssetDetailsList")]
    class MessageWithAssetDetailsList: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::AssetDetailsList>> {
        methods {
            virtual(16) fn GetAssetDetailsList() -> __il::Gc<crate::Oculus::Platform::Models::AssetDetailsList>;
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::AssetDetailsList>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
