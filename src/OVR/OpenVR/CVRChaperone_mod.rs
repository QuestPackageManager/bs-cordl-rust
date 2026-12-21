use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRChaperone")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRChaperone", feature = "OVR+OpenVR+CVRChaperone")]
    class CVRChaperone: __il::Il2CppObject {
        fields {
            pub FnTable: crate::OVR::OpenVR::IVRChaperone,
        }
        methods {
            inst fn AreBoundsVisible() -> bool;
            inst fn ForceBoundsVisible(bForce: bool);
            inst fn GetBoundsColor(pOutputColorArray: __il::ByRefMut<crate::OVR::OpenVR::HmdColor_t>, nNumOutputColors: i32, flCollisionBoundsFadeDistance: f32, pOutputCameraColor: __il::ByRefMut<crate::OVR::OpenVR::HmdColor_t>);
            inst fn GetCalibrationState() -> crate::OVR::OpenVR::ChaperoneCalibrationState;
            inst fn GetPlayAreaRect(rect: __il::ByRefMut<crate::OVR::OpenVR::HmdQuad_t>) -> bool;
            inst fn GetPlayAreaSize(pSizeX: __il::ByRefMut<f32>, pSizeZ: __il::ByRefMut<f32>) -> bool;
            ctor fn New(pInterface: crate::System::IntPtr);
            inst fn ReloadInfo();
            inst fn SetSceneColor(color: crate::OVR::OpenVR::HmdColor_t);
            inst fn _ctor(pInterface: crate::System::IntPtr) = ".ctor";
        }
    }
}
