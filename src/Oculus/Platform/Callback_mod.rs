use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Callback")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Callback", feature = "Oculus+Platform+Callback")]
    class Callback: __il::Il2CppObject {
        types {
            #[cfg(feature = "Oculus+Platform+Callback+RequestCallback")]
            pub RequestCallback = crate::Oculus::Platform::Callback_RequestCallback;
            #[cfg(feature = "Oculus+Platform+Callback+RequestCallback_1")]
            pub RequestCallback_1<T> = crate::Oculus::Platform::Callback_RequestCallback_1<T>;
        }
        methods {
            static fn AddRequest(request: __il::Gc<crate::Oculus::Platform::Request>);
            static fn FlushJoinIntentNotificationQueue();
            static fn HandleMessage(msg: __il::Gc<crate::Oculus::Platform::Message>);
            static fn OnApplicationQuit();
            static fn RunCallbacks();
            static fn RunLimitedCallbacks(limit: u32);
            static fn SetNotificationCallback_Message_1_Callback0<T>(_cordl_type: crate::Oculus::Platform::Message_MessageType, callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<T>>) = "SetNotificationCallback";
            static fn SetNotificationCallback_Message_Callback1(_cordl_type: crate::Oculus::Platform::Message_MessageType, callback: __il::Gc<crate::Oculus::Platform::Message_Callback>) = "SetNotificationCallback";
        }
    }
}
#[cfg(feature = "cordl_class_Oculus+Platform+Callback+RequestCallback")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Callback/RequestCallback", feature = "Oculus+Platform+Callback+RequestCallback")]
    class Callback_RequestCallback: __il::Il2CppObject {
        fields {
            pub messageCallback: __il::Gc<crate::Oculus::Platform::Message_Callback>,
        }
        methods {
            virtual(4) fn HandleMessage(msg: __il::Gc<crate::Oculus::Platform::Message>);
            ctor fn New_0();
            ctor fn New_Message_Callback1(callback: __il::Gc<crate::Oculus::Platform::Message_Callback>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Message_Callback1(callback: __il::Gc<crate::Oculus::Platform::Message_Callback>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Oculus+Platform+Callback+RequestCallback_1")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Callback/RequestCallback`1", feature = "Oculus+Platform+Callback+RequestCallback_1")]
    class Callback_RequestCallback_1<T>: crate::Oculus::Platform::Callback_RequestCallback {
        fields {
            pub callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<T>>,
        }
        methods {
            virtual(4) fn HandleMessage(msg: __il::Gc<crate::Oculus::Platform::Message>);
            ctor fn New(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<T>>);
            inst fn _ctor(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<T>>) = ".ctor";
        }
    }
}
