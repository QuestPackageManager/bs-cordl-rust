use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+HttpContinueDelegate")]
cordl_type! {
    #[il2cpp("System.Net", "HttpContinueDelegate", feature = "System+Net+HttpContinueDelegate")]
    class HttpContinueDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(StatusCode: i32, httpHeaders: __il::Gc<crate::System::Net::WebHeaderCollection>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
