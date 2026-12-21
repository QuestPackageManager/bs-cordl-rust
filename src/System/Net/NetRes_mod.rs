use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetRes")]
cordl_type! {
    #[il2cpp("System.Net", "NetRes", feature = "System+Net+NetRes")]
    class NetRes: __il::Il2CppObject {
        methods {
            static fn GetWebStatusCodeString(statusCode: crate::System::Net::FtpStatusCode, statusDescription: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetWebStatusString_Il2CppString_WebExceptionStatus0(Res: __il::Gc<__il::Il2CppString>, Status: crate::System::Net::WebExceptionStatus) -> __il::Gc<__il::Il2CppString> = "GetWebStatusString";
            static fn GetWebStatusString_WebExceptionStatus1(Status: crate::System::Net::WebExceptionStatus) -> __il::Gc<__il::Il2CppString> = "GetWebStatusString";
        }
    }
}
