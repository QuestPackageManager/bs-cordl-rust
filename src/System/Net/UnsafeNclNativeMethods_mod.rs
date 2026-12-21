use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+UnsafeNclNativeMethods")]
cordl_type! {
    #[il2cpp("System.Net", "UnsafeNclNativeMethods", feature = "System+Net+UnsafeNclNativeMethods")]
    class UnsafeNclNativeMethods: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Net+UnsafeNclNativeMethods+HttpApi")]
            pub HttpApi = crate::System::Net::UnsafeNclNativeMethods_HttpApi;
            #[cfg(feature = "System+Net+UnsafeNclNativeMethods+SecureStringHelper")]
            pub SecureStringHelper = crate::System::Net::UnsafeNclNativeMethods_SecureStringHelper;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+UnsafeNclNativeMethods+HttpApi")]
cordl_type! {
    #[il2cpp("System.Net", "UnsafeNclNativeMethods/HttpApi", feature = "System+Net+UnsafeNclNativeMethods+HttpApi")]
    class UnsafeNclNativeMethods_HttpApi: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Net+UnsafeNclNativeMethods+HttpApi+HTTP_REQUEST_HEADER_ID")]
            pub HTTP_REQUEST_HEADER_ID = crate::System::Net::UnsafeNclNativeMethods_HttpApi_HTTP_REQUEST_HEADER_ID;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+UnsafeNclNativeMethods+HttpApi+HTTP_REQUEST_HEADER_ID")]
cordl_type! {
    #[il2cpp("System.Net", "UnsafeNclNativeMethods/HttpApi/HTTP_REQUEST_HEADER_ID", feature = "System+Net+UnsafeNclNativeMethods+HttpApi+HTTP_REQUEST_HEADER_ID")]
    class UnsafeNclNativeMethods_HttpApi_HTTP_REQUEST_HEADER_ID: __il::Il2CppObject {
        methods {
            static fn ToString(position: i32) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+UnsafeNclNativeMethods+SecureStringHelper")]
cordl_type! {
    #[il2cpp("System.Net", "UnsafeNclNativeMethods/SecureStringHelper", feature = "System+Net+UnsafeNclNativeMethods+SecureStringHelper")]
    class UnsafeNclNativeMethods_SecureStringHelper: __il::Il2CppObject {
        methods {
            static fn CreateSecureString(plainString: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Security::SecureString>;
            static fn CreateString(secureString: __il::Gc<crate::System::Security::SecureString>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
