use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+EndPointManager")]
cordl_type! {
    #[il2cpp("System.Net", "EndPointManager", feature = "System+Net+EndPointManager")]
    class EndPointManager: __il::Il2CppObject {
        methods {
            static fn AddListener(listener: __il::Gc<crate::System::Net::HttpListener>);
            static fn AddPrefix(prefix: __il::Gc<__il::Il2CppString>, listener: __il::Gc<crate::System::Net::HttpListener>);
            static fn AddPrefixInternal(p: __il::Gc<__il::Il2CppString>, listener: __il::Gc<crate::System::Net::HttpListener>);
            static fn GetEPListener(host: __il::Gc<__il::Il2CppString>, port: i32, listener: __il::Gc<crate::System::Net::HttpListener>, secure: bool) -> __il::Gc<crate::System::Net::EndPointListener>;
            static fn RemoveEndPoint(epl: __il::Gc<crate::System::Net::EndPointListener>, ep: __il::Gc<crate::System::Net::IPEndPoint>);
            static fn RemoveListener(listener: __il::Gc<crate::System::Net::HttpListener>);
            static fn RemovePrefix(prefix: __il::Gc<__il::Il2CppString>, listener: __il::Gc<crate::System::Net::HttpListener>);
            static fn RemovePrefixInternal(prefix: __il::Gc<__il::Il2CppString>, listener: __il::Gc<crate::System::Net::HttpListener>);
        }
    }
}
