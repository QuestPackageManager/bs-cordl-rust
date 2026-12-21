use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithAssetDetails")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithAssetDetails", feature = "Oculus+Platform+MessageWithAssetDetails")]
    class MessageWithAssetDetails: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::AssetDetails>> {
        methods {
            virtual(15) fn GetAssetDetails() -> __il::Gc<crate::Oculus::Platform::Models::AssetDetails>;
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::AssetDetails>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
