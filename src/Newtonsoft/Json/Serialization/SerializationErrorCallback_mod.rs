use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+SerializationErrorCallback")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "SerializationErrorCallback", feature = "Newtonsoft+Json+Serialization+SerializationErrorCallback")]
    class SerializationErrorCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(o: __il::Gc<__il::Il2CppObject>, context: crate::System::Runtime::Serialization::StreamingContext, errorContext: __il::Gc<crate::Newtonsoft::Json::Serialization::ErrorContext>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(o: __il::Gc<__il::Il2CppObject>, context: crate::System::Runtime::Serialization::StreamingContext, errorContext: __il::Gc<crate::Newtonsoft::Json::Serialization::ErrorContext>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
