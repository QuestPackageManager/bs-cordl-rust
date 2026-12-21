use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Request")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Request", feature = "Oculus+Platform+Request")]
    class Request: __il::Il2CppObject {
        fields {
            pub callback_: __il::Gc<crate::Oculus::Platform::Message_Callback>,
            pub _RequestID_k__BackingField: u64,
        }
        methods {
            virtual(4) fn HandleMessage(msg: __il::Gc<crate::Oculus::Platform::Message>);
            ctor fn New(requestID: u64);
            inst fn OnComplete(callback: __il::Gc<crate::Oculus::Platform::Message_Callback>) -> __il::Gc<crate::Oculus::Platform::Request>;
            static fn RunCallbacks(limit: u32);
            inst fn _ctor(requestID: u64) = ".ctor";
            inst fn get_RequestID() -> u64;
            inst fn set_RequestID(value: u64);
        }
    }
}
