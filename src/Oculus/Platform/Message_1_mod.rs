use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Message_1")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Message`1", feature = "Oculus+Platform+Message_1")]
    class Message_1<T>: crate::Oculus::Platform::Message, contract = Message_1_Methods {
        fields {
            pub data: T,
        }
        types {
            #[cfg(feature = "Oculus+Platform+Message_1+Callback")]
            pub Callback = crate::Oculus::Platform::Message_1_Callback<T>;
        }
        methods {
            abstract(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> T;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
            inst fn get_Data() -> T;
        }
    }
}
#[cfg(feature = "cordl_class_Oculus+Platform+Message_1+Callback")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Message`1/Callback", feature = "Oculus+Platform+Message_1+Callback")]
    class Message_1_Callback<T>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(message: __il::Gc<crate::Oculus::Platform::Message_1<T>>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(message: __il::Gc<crate::Oculus::Platform::Message_1<T>>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
