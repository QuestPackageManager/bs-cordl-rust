use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+BindIPEndPoint")]
cordl_type! {
    #[il2cpp("System.Net", "BindIPEndPoint", feature = "System+Net+BindIPEndPoint")]
    class BindIPEndPoint: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(servicePoint: __il::Gc<crate::System::Net::ServicePoint>, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, retryCount: i32) -> __il::Gc<crate::System::Net::IPEndPoint>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
