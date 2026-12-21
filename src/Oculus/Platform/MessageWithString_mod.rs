use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithString")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithString", feature = "Oculus+Platform+MessageWithString")]
    class MessageWithString: crate::Oculus::Platform::Message_1<__il::Gc<__il::Il2CppString>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<__il::Il2CppString>;
            virtual(66) fn GetString() -> __il::Gc<__il::Il2CppString>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
