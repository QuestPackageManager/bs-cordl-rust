use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithAssetFileDeleteResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithAssetFileDeleteResult", feature = "Oculus+Platform+MessageWithAssetFileDeleteResult")]
    class MessageWithAssetFileDeleteResult: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::AssetFileDeleteResult>> {
        methods {
            virtual(17) fn GetAssetFileDeleteResult() -> __il::Gc<crate::Oculus::Platform::Models::AssetFileDeleteResult>;
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::AssetFileDeleteResult>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
