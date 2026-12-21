use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithUserAccountAgeCategory")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithUserAccountAgeCategory", feature = "Oculus+Platform+MessageWithUserAccountAgeCategory")]
    class MessageWithUserAccountAgeCategory: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::UserAccountAgeCategory>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::UserAccountAgeCategory>;
            virtual(69) fn GetUserAccountAgeCategory() -> __il::Gc<crate::Oculus::Platform::Models::UserAccountAgeCategory>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
