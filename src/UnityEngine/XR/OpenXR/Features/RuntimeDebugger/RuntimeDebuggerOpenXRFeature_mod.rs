use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+RuntimeDebugger+RuntimeDebuggerOpenXRFeature"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.RuntimeDebugger", "RuntimeDebuggerOpenXRFeature", feature = "UnityEngine+XR+OpenXR+Features+RuntimeDebugger+RuntimeDebuggerOpenXRFeature")]
    class RuntimeDebuggerOpenXRFeature: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature, fields_at = 0x6c, marker = UnityObject {
        fields {
            pub cacheSize: u32,
            pub perThreadCacheSize: u32,
            pub lutOffset: u32,
        }
        consts {
            Library: &'static str = "openxr_runtime_debugger";
        }
        methods {
            virtual(4) fn HookGetInstanceProcAddr(func: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn Native_EndDataAccess();
            static fn Native_GetDataForRead(ptr: __il::ByRefMut<crate::System::IntPtr>, _cordl_size: __il::ByRefMut<u32>) -> bool;
            static fn Native_GetLUTData(ptr: __il::ByRefMut<crate::System::IntPtr>, _cordl_size: __il::ByRefMut<u32>, offset: u32);
            static fn Native_HookGetInstanceProcAddr(func: crate::System::IntPtr, cacheSize: u32, perThreadCacheSize: u32) -> crate::System::IntPtr;
            static fn Native_StartDataAccess();
            ctor fn New();
            inst fn RecvMsg(args: __il::Gc<crate::UnityEngine::Networking::PlayerConnection::MessageEventArgs>);
            inst fn _ctor() = ".ctor";
        }
    }
}
