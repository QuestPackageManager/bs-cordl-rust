use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithAvatarEditorResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithAvatarEditorResult", feature = "Oculus+Platform+MessageWithAvatarEditorResult")]
    class MessageWithAvatarEditorResult: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::AvatarEditorResult>> {
        methods {
            virtual(21) fn GetAvatarEditorResult() -> __il::Gc<crate::Oculus::Platform::Models::AvatarEditorResult>;
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::AvatarEditorResult>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
