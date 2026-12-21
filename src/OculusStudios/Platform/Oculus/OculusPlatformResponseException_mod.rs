use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Oculus+OculusPlatformResponseException")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Oculus", "OculusPlatformResponseException", feature = "OculusStudios+Platform+Oculus+OculusPlatformResponseException")]
    class OculusPlatformResponseException: crate::System::Exception {
        fields {
            pub error: __il::Gc<crate::Oculus::Platform::Models::Error>,
            pub errorCode: crate::OculusStudios::Platform::Oculus::OculusPlatformResponseErrorCode,
            pub httpCode: crate::System::Net::HttpStatusCode,
        }
        methods {
            ctor fn New_Error0(error: __il::Gc<crate::Oculus::Platform::Models::Error>);
            ctor fn New_Il2CppString_Error1(message: __il::Gc<__il::Il2CppString>, error: __il::Gc<crate::Oculus::Platform::Models::Error>);
            static fn ParseMessage(message: __il::Gc<__il::Il2CppString>, error: __il::Gc<crate::Oculus::Platform::Models::Error>, errorCode: __il::ByRefMut<crate::OculusStudios::Platform::Oculus::OculusPlatformResponseErrorCode>, httpCode: __il::ByRefMut<crate::System::Net::HttpStatusCode>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Error0(error: __il::Gc<crate::Oculus::Platform::Models::Error>) = ".ctor";
            inst fn _ctor_Il2CppString_Error1(message: __il::Gc<__il::Il2CppString>, error: __il::Gc<crate::Oculus::Platform::Models::Error>) = ".ctor";
            inst fn get_message() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
