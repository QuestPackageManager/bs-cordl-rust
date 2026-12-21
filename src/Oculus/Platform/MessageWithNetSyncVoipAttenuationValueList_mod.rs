use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithNetSyncVoipAttenuationValueList")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithNetSyncVoipAttenuationValueList", feature = "Oculus+Platform+MessageWithNetSyncVoipAttenuationValueList")]
    class MessageWithNetSyncVoipAttenuationValueList: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::NetSyncVoipAttenuationValueList>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::NetSyncVoipAttenuationValueList>;
            virtual(52) fn GetNetSyncVoipAttenuationValueList() -> __il::Gc<crate::Oculus::Platform::Models::NetSyncVoipAttenuationValueList>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
