use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+WindowsPlatform")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "WindowsPlatform", feature = "Oculus+Platform+WindowsPlatform")]
    class WindowsPlatform: __il::Il2CppObject {
        types {
            #[cfg(feature = "Oculus+Platform+WindowsPlatform+UnityLogDelegate")]
            pub UnityLogDelegate = crate::Oculus::Platform::WindowsPlatform_UnityLogDelegate;
        }
        methods {
            inst fn AsyncInitialize(appId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::PlatformInitialize>>>;
            inst fn CPPLogCallback(tag: crate::System::IntPtr, message: crate::System::IntPtr);
            inst fn Initialize(appId: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn getCallbackPointer() -> crate::System::IntPtr;
        }
    }
}
#[cfg(feature = "cordl_class_Oculus+Platform+WindowsPlatform+UnityLogDelegate")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "WindowsPlatform/UnityLogDelegate", feature = "Oculus+Platform+WindowsPlatform+UnityLogDelegate")]
    class WindowsPlatform_UnityLogDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(tag: crate::System::IntPtr, msg: crate::System::IntPtr, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(tag: crate::System::IntPtr, msg: crate::System::IntPtr);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
