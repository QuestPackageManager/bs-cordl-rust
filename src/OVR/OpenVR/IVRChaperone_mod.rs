use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperone")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperone", feature = "OVR+OpenVR+IVRChaperone")]
    struct IVRChaperone {
        fields {
            pub GetCalibrationState: __il::Gc<crate::OVR::OpenVR::IVRChaperone__GetCalibrationState>,
            pub GetPlayAreaSize: __il::Gc<crate::OVR::OpenVR::IVRChaperone__GetPlayAreaSize>,
            pub GetPlayAreaRect: __il::Gc<crate::OVR::OpenVR::IVRChaperone__GetPlayAreaRect>,
            pub ReloadInfo: __il::Gc<crate::OVR::OpenVR::IVRChaperone__ReloadInfo>,
            pub SetSceneColor: __il::Gc<crate::OVR::OpenVR::IVRChaperone__SetSceneColor>,
            pub GetBoundsColor: __il::Gc<crate::OVR::OpenVR::IVRChaperone__GetBoundsColor>,
            pub AreBoundsVisible: __il::Gc<crate::OVR::OpenVR::IVRChaperone__AreBoundsVisible>,
            pub ForceBoundsVisible: __il::Gc<crate::OVR::OpenVR::IVRChaperone__ForceBoundsVisible>,
        }
        types {
            #[cfg(feature = "OVR+OpenVR+IVRChaperone+_AreBoundsVisible")]
            pub _AreBoundsVisible = crate::OVR::OpenVR::IVRChaperone__AreBoundsVisible;
            #[cfg(feature = "OVR+OpenVR+IVRChaperone+_ForceBoundsVisible")]
            pub _ForceBoundsVisible = crate::OVR::OpenVR::IVRChaperone__ForceBoundsVisible;
            #[cfg(feature = "OVR+OpenVR+IVRChaperone+_GetBoundsColor")]
            pub _GetBoundsColor = crate::OVR::OpenVR::IVRChaperone__GetBoundsColor;
            #[cfg(feature = "OVR+OpenVR+IVRChaperone+_GetCalibrationState")]
            pub _GetCalibrationState = crate::OVR::OpenVR::IVRChaperone__GetCalibrationState;
            #[cfg(feature = "OVR+OpenVR+IVRChaperone+_GetPlayAreaRect")]
            pub _GetPlayAreaRect = crate::OVR::OpenVR::IVRChaperone__GetPlayAreaRect;
            #[cfg(feature = "OVR+OpenVR+IVRChaperone+_GetPlayAreaSize")]
            pub _GetPlayAreaSize = crate::OVR::OpenVR::IVRChaperone__GetPlayAreaSize;
            #[cfg(feature = "OVR+OpenVR+IVRChaperone+_ReloadInfo")]
            pub _ReloadInfo = crate::OVR::OpenVR::IVRChaperone__ReloadInfo;
            #[cfg(feature = "OVR+OpenVR+IVRChaperone+_SetSceneColor")]
            pub _SetSceneColor = crate::OVR::OpenVR::IVRChaperone__SetSceneColor;
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperone+_AreBoundsVisible")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperone/_AreBoundsVisible", feature = "OVR+OpenVR+IVRChaperone+_AreBoundsVisible")]
    class IVRChaperone__AreBoundsVisible: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke() -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperone+_ForceBoundsVisible")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperone/_ForceBoundsVisible", feature = "OVR+OpenVR+IVRChaperone+_ForceBoundsVisible")]
    class IVRChaperone__ForceBoundsVisible: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(bForce: bool, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(bForce: bool);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperone+_GetBoundsColor")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperone/_GetBoundsColor", feature = "OVR+OpenVR+IVRChaperone+_GetBoundsColor")]
    class IVRChaperone__GetBoundsColor: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pOutputColorArray: __il::ByRefMut<crate::OVR::OpenVR::HmdColor_t>, nNumOutputColors: i32, flCollisionBoundsFadeDistance: f32, pOutputCameraColor: __il::ByRefMut<crate::OVR::OpenVR::HmdColor_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pOutputColorArray: __il::ByRefMut<crate::OVR::OpenVR::HmdColor_t>, pOutputCameraColor: __il::ByRefMut<crate::OVR::OpenVR::HmdColor_t>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pOutputColorArray: __il::ByRefMut<crate::OVR::OpenVR::HmdColor_t>, nNumOutputColors: i32, flCollisionBoundsFadeDistance: f32, pOutputCameraColor: __il::ByRefMut<crate::OVR::OpenVR::HmdColor_t>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperone+_GetCalibrationState")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperone/_GetCalibrationState", feature = "OVR+OpenVR+IVRChaperone+_GetCalibrationState")]
    class IVRChaperone__GetCalibrationState: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::ChaperoneCalibrationState;
            virtual(13) fn Invoke() -> crate::OVR::OpenVR::ChaperoneCalibrationState;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperone+_GetPlayAreaRect")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperone/_GetPlayAreaRect", feature = "OVR+OpenVR+IVRChaperone+_GetPlayAreaRect")]
    class IVRChaperone__GetPlayAreaRect: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(rect: __il::ByRefMut<crate::OVR::OpenVR::HmdQuad_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(rect: __il::ByRefMut<crate::OVR::OpenVR::HmdQuad_t>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(rect: __il::ByRefMut<crate::OVR::OpenVR::HmdQuad_t>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperone+_GetPlayAreaSize")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperone/_GetPlayAreaSize", feature = "OVR+OpenVR+IVRChaperone+_GetPlayAreaSize")]
    class IVRChaperone__GetPlayAreaSize: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pSizeX: __il::ByRefMut<f32>, pSizeZ: __il::ByRefMut<f32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pSizeX: __il::ByRefMut<f32>, pSizeZ: __il::ByRefMut<f32>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pSizeX: __il::ByRefMut<f32>, pSizeZ: __il::ByRefMut<f32>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperone+_ReloadInfo")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperone/_ReloadInfo", feature = "OVR+OpenVR+IVRChaperone+_ReloadInfo")]
    class IVRChaperone__ReloadInfo: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperone+_SetSceneColor")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperone/_SetSceneColor", feature = "OVR+OpenVR+IVRChaperone+_SetSceneColor")]
    class IVRChaperone__SetSceneColor: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(color: crate::OVR::OpenVR::HmdColor_t, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(color: crate::OVR::OpenVR::HmdColor_t);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
