use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+StandalonePlatform")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "StandalonePlatform", feature = "Oculus+Platform+StandalonePlatform")]
    class StandalonePlatform: __il::Il2CppObject {
        types {
            #[cfg(feature = "Oculus+Platform+StandalonePlatform+UnityLogDelegate")]
            pub UnityLogDelegate = crate::Oculus::Platform::StandalonePlatform_UnityLogDelegate;
        }
        methods {
            inst fn AsyncInitialize(appID: u64, accessToken: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::PlatformInitialize>>>;
            inst fn AsyncInitializeWithAccessTokenAndOptions(appId: __il::Gc<__il::Il2CppString>, accessToken: __il::Gc<__il::Il2CppString>, initConfigOptions: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::Oculus::Platform::InitConfigOptions, bool>>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::PlatformInitialize>>>;
            inst fn InitializeInEditor() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::PlatformInitialize>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Oculus+Platform+StandalonePlatform+UnityLogDelegate")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "StandalonePlatform/UnityLogDelegate", feature = "Oculus+Platform+StandalonePlatform+UnityLogDelegate")]
    class StandalonePlatform_UnityLogDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(tag: crate::System::IntPtr, msg: crate::System::IntPtr, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(tag: crate::System::IntPtr, msg: crate::System::IntPtr);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
