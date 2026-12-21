use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Oculus+OculusPlatformExtensions")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Oculus", "OculusPlatformExtensions", feature = "OculusStudios+Platform+Oculus+OculusPlatformExtensions")]
    class OculusPlatformExtensions: __il::Il2CppObject {
        methods {
            static fn GetAwaiter_Request1(oculusRequest: __il::Gc<crate::Oculus::Platform::Request>) -> crate::System::Runtime::CompilerServices::TaskAwaiter_1<__il::Gc<crate::Oculus::Platform::Message>> = "GetAwaiter";
            static fn GetAwaiter_Request_1_0<T>(oculusRequest: __il::Gc<crate::Oculus::Platform::Request_1<T>>) -> crate::System::Runtime::CompilerServices::TaskAwaiter_1<__il::Gc<crate::Oculus::Platform::Message_1<T>>> = "GetAwaiter";
            static fn WaitAsync<T>(oculusRequest: __il::Gc<crate::Oculus::Platform::Request_1<T>>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::Oculus::Platform::Message_1<T>>>>;
            static fn WaitWithTimeoutAsync<T>(oculusRequest: __il::Gc<crate::Oculus::Platform::Request_1<T>>, timeout: crate::System::TimeSpan, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::Oculus::Platform::Message_1<T>>>>;
        }
    }
}
