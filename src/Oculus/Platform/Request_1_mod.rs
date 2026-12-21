use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Request_1")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Request`1", feature = "Oculus+Platform+Request_1")]
    class Request_1<T>: crate::Oculus::Platform::Request {
        fields {
            pub callback_: __il::Gc<crate::Oculus::Platform::Message_1_Callback<T>>,
        }
        methods {
            virtual(4) fn HandleMessage(msg: __il::Gc<crate::Oculus::Platform::Message>);
            ctor fn New(requestID: u64);
            inst fn OnComplete(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<T>>) -> __il::Gc<crate::Oculus::Platform::Request_1<T>>;
            inst fn _ctor(requestID: u64) = ".ctor";
        }
    }
}
