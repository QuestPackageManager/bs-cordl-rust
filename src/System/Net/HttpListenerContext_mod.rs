use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+HttpListenerContext")]
cordl_type! {
    #[il2cpp("System.Net", "HttpListenerContext", feature = "System+Net+HttpListenerContext")]
    class HttpListenerContext: __il::Il2CppObject {
        fields {
            pub request: __il::Gc<crate::System::Net::HttpListenerRequest>,
            pub response: __il::Gc<crate::System::Net::HttpListenerResponse>,
            pub user: __il::Gc<crate::System::Security::Principal::IPrincipal>,
            pub cnc: __il::Gc<crate::System::Net::HttpConnection>,
            pub error: __il::Gc<__il::Il2CppString>,
            pub err_status: i32,
            pub Listener: __il::Gc<crate::System::Net::HttpListener>,
        }
        methods {
            ctor fn New(cnc: __il::Gc<crate::System::Net::HttpConnection>);
            inst fn ParseAuthentication(expectedSchemes: crate::System::Net::AuthenticationSchemes);
            inst fn ParseBasicAuthentication(authData: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Security::Principal::IPrincipal>;
            inst fn _ctor(cnc: __il::Gc<crate::System::Net::HttpConnection>) = ".ctor";
            inst fn get_Connection() -> __il::Gc<crate::System::Net::HttpConnection>;
            inst fn get_ErrorMessage() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ErrorStatus() -> i32;
            inst fn get_HaveError() -> bool;
            inst fn get_Request() -> __il::Gc<crate::System::Net::HttpListenerRequest>;
            inst fn get_Response() -> __il::Gc<crate::System::Net::HttpListenerResponse>;
            inst fn set_ErrorMessage(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ErrorStatus(value: i32);
        }
    }
}
