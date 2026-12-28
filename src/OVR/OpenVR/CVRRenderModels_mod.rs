use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRRenderModels")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRRenderModels", feature = "OVR+OpenVR+CVRRenderModels")]
    class CVRRenderModels: __il::Il2CppObject {
        fields {
            pub FnTable: crate::OVR::OpenVR::IVRRenderModels,
        }
        types {
            #[cfg(feature = "OVR+OpenVR+CVRRenderModels+GetComponentStateUnion")]
            pub GetComponentStateUnion = crate::OVR::OpenVR::CVRRenderModels_GetComponentStateUnion;
            #[cfg(feature = "OVR+OpenVR+CVRRenderModels+_GetComponentStatePacked")]
            pub _GetComponentStatePacked = crate::OVR::OpenVR::CVRRenderModels__GetComponentStatePacked;
        }
        methods {
            inst fn FreeRenderModel(pRenderModel: crate::System::IntPtr);
            inst fn FreeTexture(pTexture: crate::System::IntPtr);
            inst fn FreeTextureD3D11(pD3D11Texture2D: crate::System::IntPtr);
            inst fn GetComponentButtonMask(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchComponentName: __il::Gc<__il::Il2CppString>) -> u64;
            inst fn GetComponentCount(pchRenderModelName: __il::Gc<__il::Il2CppString>) -> u32;
            inst fn GetComponentName(pchRenderModelName: __il::Gc<__il::Il2CppString>, unComponentIndex: u32, pchComponentName: __il::Gc<crate::System::Text::StringBuilder>, unComponentNameLen: u32) -> u32;
            inst fn GetComponentRenderModelName(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchComponentName: __il::Gc<__il::Il2CppString>, pchComponentRenderModelName: __il::Gc<crate::System::Text::StringBuilder>, unComponentRenderModelNameLen: u32) -> u32;
            inst fn GetComponentState(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchComponentName: __il::Gc<__il::Il2CppString>, pControllerState: __il::ByRefMut<crate::OVR::OpenVR::VRControllerState_t>, pState: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_ControllerMode_State_t>, pComponentState: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_ComponentState_t>) -> bool;
            inst fn GetComponentStateForDevicePath(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchComponentName: __il::Gc<__il::Il2CppString>, devicePath: u64, pState: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_ControllerMode_State_t>, pComponentState: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_ComponentState_t>) -> bool;
            inst fn GetRenderModelCount() -> u32;
            inst fn GetRenderModelErrorNameFromEnum(error: crate::OVR::OpenVR::EVRRenderModelError) -> __il::Gc<__il::Il2CppString>;
            inst fn GetRenderModelName(unRenderModelIndex: u32, pchRenderModelName: __il::Gc<crate::System::Text::StringBuilder>, unRenderModelNameLen: u32) -> u32;
            inst fn GetRenderModelOriginalPath(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchOriginalPath: __il::Gc<crate::System::Text::StringBuilder>, unOriginalPathLen: u32, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRRenderModelError>) -> u32;
            inst fn GetRenderModelThumbnailURL(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchThumbnailURL: __il::Gc<crate::System::Text::StringBuilder>, unThumbnailURLLen: u32, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRRenderModelError>) -> u32;
            inst fn LoadIntoTextureD3D11_Async(textureId: i32, pDstTexture: crate::System::IntPtr) -> crate::OVR::OpenVR::EVRRenderModelError;
            inst fn LoadRenderModel_Async(pchRenderModelName: __il::Gc<__il::Il2CppString>, ppRenderModel: __il::ByRefMut<crate::System::IntPtr>) -> crate::OVR::OpenVR::EVRRenderModelError;
            inst fn LoadTextureD3D11_Async(textureId: i32, pD3D11Device: crate::System::IntPtr, ppD3D11Texture2D: __il::ByRefMut<crate::System::IntPtr>) -> crate::OVR::OpenVR::EVRRenderModelError;
            inst fn LoadTexture_Async(textureId: i32, ppTexture: __il::ByRefMut<crate::System::IntPtr>) -> crate::OVR::OpenVR::EVRRenderModelError;
            ctor fn New(pInterface: crate::System::IntPtr);
            inst fn RenderModelHasComponent(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchComponentName: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn _ctor(pInterface: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRRenderModels+GetComponentStateUnion")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRRenderModels/GetComponentStateUnion", feature = "OVR+OpenVR+CVRRenderModels+GetComponentStateUnion")]
    struct CVRRenderModels_GetComponentStateUnion, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<8, u64>,
        }
        accessors {
            unsafe fn pGetComponentState, set_pGetComponentState: __il::Gc<crate::OVR::OpenVR::IVRRenderModels__GetComponentState> = 0x0;
            unsafe fn pGetComponentStatePacked, set_pGetComponentStatePacked: __il::Gc<crate::OVR::OpenVR::CVRRenderModels__GetComponentStatePacked> = 0x0;
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRRenderModels+_GetComponentStatePacked")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRRenderModels/_GetComponentStatePacked", feature = "OVR+OpenVR+CVRRenderModels+_GetComponentStatePacked")]
    class CVRRenderModels__GetComponentStatePacked: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchComponentName: __il::Gc<__il::Il2CppString>, pControllerState: __il::ByRefMut<crate::OVR::OpenVR::VRControllerState_t_Packed>, pState: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_ControllerMode_State_t>, pComponentState: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_ComponentState_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pControllerState: __il::ByRefMut<crate::OVR::OpenVR::VRControllerState_t_Packed>, pState: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_ControllerMode_State_t>, pComponentState: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_ComponentState_t>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pchRenderModelName: __il::Gc<__il::Il2CppString>, pchComponentName: __il::Gc<__il::Il2CppString>, pControllerState: __il::ByRefMut<crate::OVR::OpenVR::VRControllerState_t_Packed>, pState: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_ControllerMode_State_t>, pComponentState: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_ComponentState_t>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
