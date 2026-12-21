use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRRenderModels")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRRenderModels", feature = "OVR+OpenVR+IVRRenderModels")]
    struct IVRRenderModels {
        fields {
            pub LoadRenderModel_Async: __il::Gc<crate::OVR::OpenVR::IVRRenderModels__LoadRenderModel_Async>,
            pub FreeRenderModel: __il::Gc<crate::OVR::OpenVR::IVRRenderModels__FreeRenderModel>,
            pub LoadTexture_Async: __il::Gc<crate::OVR::OpenVR::IVRRenderModels__LoadTexture_Async>,
            pub FreeTexture: __il::Gc<crate::OVR::OpenVR::IVRRenderModels__FreeTexture>,
            pub LoadTextureD3D11_Async: __il::Gc<crate::OVR::OpenVR::IVRRenderModels__LoadTextureD3D11_Async>,
            pub LoadIntoTextureD3D11_Async: __il::Gc<crate::OVR::OpenVR::IVRRenderModels__LoadIntoTextureD3D11_Async>,
            pub FreeTextureD3D11: __il::Gc<crate::OVR::OpenVR::IVRRenderModels__FreeTextureD3D11>,
            pub GetRenderModelName: __il::Gc<crate::OVR::OpenVR::IVRRenderModels__GetRenderModelName>,
            pub GetRenderModelCount: __il::Gc<crate::OVR::OpenVR::IVRRenderModels__GetRenderModelCount>,
            pub GetComponentCount: __il::Gc<crate::OVR::OpenVR::IVRRenderModels__GetComponentCount>,
            pub GetComponentName: __il::Gc<crate::OVR::OpenVR::IVRRenderModels__GetComponentName>,
            pub GetComponentButtonMask: __il::Gc<crate::OVR::OpenVR::IVRRenderModels__GetComponentButtonMask>,
            pub GetComponentRenderModelName: __il::Gc<crate::OVR::OpenVR::IVRRenderModels__GetComponentRenderModelName>,
            pub GetComponentStateForDevicePath: __il::Gc<crate::OVR::OpenVR::IVRRenderModels__GetComponentStateForDevicePath>,
            pub GetComponentState: __il::Gc<crate::OVR::OpenVR::IVRRenderModels__GetComponentState>,
            pub RenderModelHasComponent: __il::Gc<crate::OVR::OpenVR::IVRRenderModels__RenderModelHasComponent>,
            pub GetRenderModelThumbnailURL: __il::Gc<crate::OVR::OpenVR::IVRRenderModels__GetRenderModelThumbnailURL>,
            pub GetRenderModelOriginalPath: __il::Gc<crate::OVR::OpenVR::IVRRenderModels__GetRenderModelOriginalPath>,
            pub GetRenderModelErrorNameFromEnum: __il::Gc<crate::OVR::OpenVR::IVRRenderModels__GetRenderModelErrorNameFromEnum>,
        }
        types {
            #[cfg(feature = "OVR+OpenVR+IVRRenderModels+_FreeRenderModel")]
            pub _FreeRenderModel = crate::OVR::OpenVR::IVRRenderModels__FreeRenderModel;
            #[cfg(feature = "OVR+OpenVR+IVRRenderModels+_FreeTexture")]
            pub _FreeTexture = crate::OVR::OpenVR::IVRRenderModels__FreeTexture;
            #[cfg(feature = "OVR+OpenVR+IVRRenderModels+_FreeTextureD3D11")]
            pub _FreeTextureD3D11 = crate::OVR::OpenVR::IVRRenderModels__FreeTextureD3D11;
            #[cfg(feature = "OVR+OpenVR+IVRRenderModels+_GetComponentButtonMask")]
            pub _GetComponentButtonMask = crate::OVR::OpenVR::IVRRenderModels__GetComponentButtonMask;
            #[cfg(feature = "OVR+OpenVR+IVRRenderModels+_GetComponentCount")]
            pub _GetComponentCount = crate::OVR::OpenVR::IVRRenderModels__GetComponentCount;
            #[cfg(feature = "OVR+OpenVR+IVRRenderModels+_GetComponentName")]
            pub _GetComponentName = crate::OVR::OpenVR::IVRRenderModels__GetComponentName;
            #[cfg(feature = "OVR+OpenVR+IVRRenderModels+_GetComponentRenderModelName")]
            pub _GetComponentRenderModelName = crate::OVR::OpenVR::IVRRenderModels__GetComponentRenderModelName;
            #[cfg(feature = "OVR+OpenVR+IVRRenderModels+_GetComponentState")]
            pub _GetComponentState = crate::OVR::OpenVR::IVRRenderModels__GetComponentState;
            #[cfg(feature = "OVR+OpenVR+IVRRenderModels+_GetComponentStateForDevicePath")]
            pub _GetComponentStateForDevicePath = crate::OVR::OpenVR::IVRRenderModels__GetComponentStateForDevicePath;
            #[cfg(feature = "OVR+OpenVR+IVRRenderModels+_GetRenderModelCount")]
            pub _GetRenderModelCount = crate::OVR::OpenVR::IVRRenderModels__GetRenderModelCount;
            #[cfg(feature = "OVR+OpenVR+IVRRenderModels+_GetRenderModelErrorNameFromEnum")]
            pub _GetRenderModelErrorNameFromEnum = crate::OVR::OpenVR::IVRRenderModels__GetRenderModelErrorNameFromEnum;
            #[cfg(feature = "OVR+OpenVR+IVRRenderModels+_GetRenderModelName")]
            pub _GetRenderModelName = crate::OVR::OpenVR::IVRRenderModels__GetRenderModelName;
            #[cfg(feature = "OVR+OpenVR+IVRRenderModels+_GetRenderModelOriginalPath")]
            pub _GetRenderModelOriginalPath = crate::OVR::OpenVR::IVRRenderModels__GetRenderModelOriginalPath;
            #[cfg(feature = "OVR+OpenVR+IVRRenderModels+_GetRenderModelThumbnailURL")]
            pub _GetRenderModelThumbnailURL = crate::OVR::OpenVR::IVRRenderModels__GetRenderModelThumbnailURL;
            #[cfg(feature = "OVR+OpenVR+IVRRenderModels+_LoadIntoTextureD3D11_Async")]
            pub _LoadIntoTextureD3D11_Async = crate::OVR::OpenVR::IVRRenderModels__LoadIntoTextureD3D11_Async;
            #[cfg(feature = "OVR+OpenVR+IVRRenderModels+_LoadRenderModel_Async")]
            pub _LoadRenderModel_Async = crate::OVR::OpenVR::IVRRenderModels__LoadRenderModel_Async;
            #[cfg(feature = "OVR+OpenVR+IVRRenderModels+_LoadTextureD3D11_Async")]
            pub _LoadTextureD3D11_Async = crate::OVR::OpenVR::IVRRenderModels__LoadTextureD3D11_Async;
            #[cfg(feature = "OVR+OpenVR+IVRRenderModels+_LoadTexture_Async")]
            pub _LoadTexture_Async = crate::OVR::OpenVR::IVRRenderModels__LoadTexture_Async;
            #[cfg(feature = "OVR+OpenVR+IVRRenderModels+_RenderModelHasComponent")]
            pub _RenderModelHasComponent = crate::OVR::OpenVR::IVRRenderModels__RenderModelHasComponent;
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRRenderModels+_FreeRenderModel")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRRenderModels/_FreeRenderModel", feature = "OVR+OpenVR+IVRRenderModels+_FreeRenderModel")]
    class IVRRenderModels__FreeRenderModel: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pRenderModel: crate::System::IntPtr, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pRenderModel: crate::System::IntPtr);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRRenderModels+_FreeTexture")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRRenderModels/_FreeTexture", feature = "OVR+OpenVR+IVRRenderModels+_FreeTexture")]
    class IVRRenderModels__FreeTexture: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pTexture: crate::System::IntPtr, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pTexture: crate::System::IntPtr);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRRenderModels+_FreeTextureD3D11")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRRenderModels/_FreeTextureD3D11", feature = "OVR+OpenVR+IVRRenderModels+_FreeTextureD3D11")]
    class IVRRenderModels__FreeTextureD3D11: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pD3D11Texture2D: crate::System::IntPtr, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pD3D11Texture2D: crate::System::IntPtr);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRRenderModels+_GetComponentButtonMask")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRRenderModels/_GetComponentButtonMask", feature = "OVR+OpenVR+IVRRenderModels+_GetComponentButtonMask")]
    class IVRRenderModels__GetComponentButtonMask: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchComponentName: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u64;
            virtual(13) fn Invoke(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchComponentName: __il::Gc<__il::Il2CppString>) -> u64;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRRenderModels+_GetComponentCount")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRRenderModels/_GetComponentCount", feature = "OVR+OpenVR+IVRRenderModels+_GetComponentCount")]
    class IVRRenderModels__GetComponentCount: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchRenderModelName: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(pchRenderModelName: __il::Gc<__il::Il2CppString>) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRRenderModels+_GetComponentName")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRRenderModels/_GetComponentName", feature = "OVR+OpenVR+IVRRenderModels+_GetComponentName")]
    class IVRRenderModels__GetComponentName: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchRenderModelName: __il::Gc<__il::Il2CppString>, unComponentIndex: u32, pchComponentName: __il::Gc<crate::System::Text::StringBuilder>, unComponentNameLen: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(pchRenderModelName: __il::Gc<__il::Il2CppString>, unComponentIndex: u32, pchComponentName: __il::Gc<crate::System::Text::StringBuilder>, unComponentNameLen: u32) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRRenderModels+_GetComponentRenderModelName")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRRenderModels/_GetComponentRenderModelName", feature = "OVR+OpenVR+IVRRenderModels+_GetComponentRenderModelName")]
    class IVRRenderModels__GetComponentRenderModelName: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchComponentName: __il::Gc<__il::Il2CppString>, pchComponentRenderModelName: __il::Gc<crate::System::Text::StringBuilder>, unComponentRenderModelNameLen: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchComponentName: __il::Gc<__il::Il2CppString>, pchComponentRenderModelName: __il::Gc<crate::System::Text::StringBuilder>, unComponentRenderModelNameLen: u32) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRRenderModels+_GetComponentState")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRRenderModels/_GetComponentState", feature = "OVR+OpenVR+IVRRenderModels+_GetComponentState")]
    class IVRRenderModels__GetComponentState: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchComponentName: __il::Gc<__il::Il2CppString>, pControllerState: __il::ByRefMut<crate::OVR::OpenVR::VRControllerState_t>, pState: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_ControllerMode_State_t>, pComponentState: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_ComponentState_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pControllerState: __il::ByRefMut<crate::OVR::OpenVR::VRControllerState_t>, pState: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_ControllerMode_State_t>, pComponentState: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_ComponentState_t>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchComponentName: __il::Gc<__il::Il2CppString>, pControllerState: __il::ByRefMut<crate::OVR::OpenVR::VRControllerState_t>, pState: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_ControllerMode_State_t>, pComponentState: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_ComponentState_t>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRRenderModels+_GetComponentStateForDevicePath")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRRenderModels/_GetComponentStateForDevicePath", feature = "OVR+OpenVR+IVRRenderModels+_GetComponentStateForDevicePath")]
    class IVRRenderModels__GetComponentStateForDevicePath: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchComponentName: __il::Gc<__il::Il2CppString>, devicePath: u64, pState: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_ControllerMode_State_t>, pComponentState: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_ComponentState_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pState: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_ControllerMode_State_t>, pComponentState: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_ComponentState_t>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchComponentName: __il::Gc<__il::Il2CppString>, devicePath: u64, pState: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_ControllerMode_State_t>, pComponentState: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_ComponentState_t>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRRenderModels+_GetRenderModelCount")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRRenderModels/_GetRenderModelCount", feature = "OVR+OpenVR+IVRRenderModels+_GetRenderModelCount")]
    class IVRRenderModels__GetRenderModelCount: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke() -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRRenderModels+_GetRenderModelErrorNameFromEnum")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRRenderModels/_GetRenderModelErrorNameFromEnum", feature = "OVR+OpenVR+IVRRenderModels+_GetRenderModelErrorNameFromEnum")]
    class IVRRenderModels__GetRenderModelErrorNameFromEnum: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(error: crate::OVR::OpenVR::EVRRenderModelError, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::System::IntPtr;
            virtual(13) fn Invoke(error: crate::OVR::OpenVR::EVRRenderModelError) -> crate::System::IntPtr;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRRenderModels+_GetRenderModelName")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRRenderModels/_GetRenderModelName", feature = "OVR+OpenVR+IVRRenderModels+_GetRenderModelName")]
    class IVRRenderModels__GetRenderModelName: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unRenderModelIndex: u32, pchRenderModelName: __il::Gc<crate::System::Text::StringBuilder>, unRenderModelNameLen: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(unRenderModelIndex: u32, pchRenderModelName: __il::Gc<crate::System::Text::StringBuilder>, unRenderModelNameLen: u32) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRRenderModels+_GetRenderModelOriginalPath")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRRenderModels/_GetRenderModelOriginalPath", feature = "OVR+OpenVR+IVRRenderModels+_GetRenderModelOriginalPath")]
    class IVRRenderModels__GetRenderModelOriginalPath: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchOriginalPath: __il::Gc<crate::System::Text::StringBuilder>, unOriginalPathLen: u32, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRRenderModelError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(peError: __il::ByRefMut<crate::OVR::OpenVR::EVRRenderModelError>, result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchOriginalPath: __il::Gc<crate::System::Text::StringBuilder>, unOriginalPathLen: u32, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRRenderModelError>) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRRenderModels+_GetRenderModelThumbnailURL")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRRenderModels/_GetRenderModelThumbnailURL", feature = "OVR+OpenVR+IVRRenderModels+_GetRenderModelThumbnailURL")]
    class IVRRenderModels__GetRenderModelThumbnailURL: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchThumbnailURL: __il::Gc<crate::System::Text::StringBuilder>, unThumbnailURLLen: u32, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRRenderModelError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(peError: __il::ByRefMut<crate::OVR::OpenVR::EVRRenderModelError>, result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchThumbnailURL: __il::Gc<crate::System::Text::StringBuilder>, unThumbnailURLLen: u32, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRRenderModelError>) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRRenderModels+_LoadIntoTextureD3D11_Async")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRRenderModels/_LoadIntoTextureD3D11_Async", feature = "OVR+OpenVR+IVRRenderModels+_LoadIntoTextureD3D11_Async")]
    class IVRRenderModels__LoadIntoTextureD3D11_Async: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(textureId: i32, pDstTexture: crate::System::IntPtr, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRRenderModelError;
            virtual(13) fn Invoke(textureId: i32, pDstTexture: crate::System::IntPtr) -> crate::OVR::OpenVR::EVRRenderModelError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRRenderModels+_LoadRenderModel_Async")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRRenderModels/_LoadRenderModel_Async", feature = "OVR+OpenVR+IVRRenderModels+_LoadRenderModel_Async")]
    class IVRRenderModels__LoadRenderModel_Async: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchRenderModelName: __il::Gc<__il::Il2CppString>, ppRenderModel: __il::ByRefMut<crate::System::IntPtr>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(ppRenderModel: __il::ByRefMut<crate::System::IntPtr>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRRenderModelError;
            virtual(13) fn Invoke(pchRenderModelName: __il::Gc<__il::Il2CppString>, ppRenderModel: __il::ByRefMut<crate::System::IntPtr>) -> crate::OVR::OpenVR::EVRRenderModelError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRRenderModels+_LoadTextureD3D11_Async")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRRenderModels/_LoadTextureD3D11_Async", feature = "OVR+OpenVR+IVRRenderModels+_LoadTextureD3D11_Async")]
    class IVRRenderModels__LoadTextureD3D11_Async: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(textureId: i32, pD3D11Device: crate::System::IntPtr, ppD3D11Texture2D: __il::ByRefMut<crate::System::IntPtr>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(ppD3D11Texture2D: __il::ByRefMut<crate::System::IntPtr>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRRenderModelError;
            virtual(13) fn Invoke(textureId: i32, pD3D11Device: crate::System::IntPtr, ppD3D11Texture2D: __il::ByRefMut<crate::System::IntPtr>) -> crate::OVR::OpenVR::EVRRenderModelError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRRenderModels+_LoadTexture_Async")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRRenderModels/_LoadTexture_Async", feature = "OVR+OpenVR+IVRRenderModels+_LoadTexture_Async")]
    class IVRRenderModels__LoadTexture_Async: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(textureId: i32, ppTexture: __il::ByRefMut<crate::System::IntPtr>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(ppTexture: __il::ByRefMut<crate::System::IntPtr>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRRenderModelError;
            virtual(13) fn Invoke(textureId: i32, ppTexture: __il::ByRefMut<crate::System::IntPtr>) -> crate::OVR::OpenVR::EVRRenderModelError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRRenderModels+_RenderModelHasComponent")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRRenderModels/_RenderModelHasComponent", feature = "OVR+OpenVR+IVRRenderModels+_RenderModelHasComponent")]
    class IVRRenderModels__RenderModelHasComponent: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchComponentName: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchComponentName: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
