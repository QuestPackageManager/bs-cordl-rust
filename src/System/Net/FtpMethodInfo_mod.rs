use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+FtpMethodInfo")]
cordl_type! {
    #[il2cpp("System.Net", "FtpMethodInfo", feature = "System+Net+FtpMethodInfo")]
    class FtpMethodInfo: __il::Il2CppObject {
        fields {
            pub Method: __il::Gc<__il::Il2CppString>,
            pub Operation: crate::System::Net::FtpOperation,
            pub Flags: crate::System::Net::FtpMethodFlags,
            pub HttpCommand: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn GetMethodInfo(method: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Net::FtpMethodInfo>;
            inst fn HasFlag(flags: crate::System::Net::FtpMethodFlags) -> bool;
            ctor fn New(method: __il::Gc<__il::Il2CppString>, operation: crate::System::Net::FtpOperation, flags: crate::System::Net::FtpMethodFlags, httpCommand: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(method: __il::Gc<__il::Il2CppString>, operation: crate::System::Net::FtpOperation, flags: crate::System::Net::FtpMethodFlags, httpCommand: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_IsCommandOnly() -> bool;
            inst fn get_IsDownload() -> bool;
            inst fn get_IsUpload() -> bool;
            inst fn get_ShouldParseForResponseUri() -> bool;
        }
    }
}
