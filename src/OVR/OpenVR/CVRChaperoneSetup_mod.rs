use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRChaperoneSetup")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRChaperoneSetup", feature = "OVR+OpenVR+CVRChaperoneSetup")]
    class CVRChaperoneSetup: __il::Il2CppObject {
        fields {
            pub FnTable: crate::OVR::OpenVR::IVRChaperoneSetup,
        }
        methods {
            inst fn CommitWorkingCopy(configFile: crate::OVR::OpenVR::EChaperoneConfigFile) -> bool;
            inst fn ExportLiveToBuffer(pBuffer: __il::Gc<crate::System::Text::StringBuilder>, pnBufferLength: __il::ByRefMut<u32>) -> bool;
            inst fn GetLiveCollisionBoundsInfo(pQuadsBuffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::HmdQuad_t>>>) -> bool;
            inst fn GetLiveCollisionBoundsTagsInfo(pTagsBuffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>) -> bool;
            inst fn GetLivePhysicalBoundsInfo(pQuadsBuffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::HmdQuad_t>>>) -> bool;
            inst fn GetLiveSeatedZeroPoseToRawTrackingPose(pmatSeatedZeroPoseToRawTrackingPose: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>) -> bool;
            inst fn GetWorkingCollisionBoundsInfo(pQuadsBuffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::HmdQuad_t>>>) -> bool;
            inst fn GetWorkingPlayAreaRect(rect: __il::ByRefMut<crate::OVR::OpenVR::HmdQuad_t>) -> bool;
            inst fn GetWorkingPlayAreaSize(pSizeX: __il::ByRefMut<f32>, pSizeZ: __il::ByRefMut<f32>) -> bool;
            inst fn GetWorkingSeatedZeroPoseToRawTrackingPose(pmatSeatedZeroPoseToRawTrackingPose: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>) -> bool;
            inst fn GetWorkingStandingZeroPoseToRawTrackingPose(pmatStandingZeroPoseToRawTrackingPose: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>) -> bool;
            inst fn ImportFromBufferToWorking(pBuffer: __il::Gc<__il::Il2CppString>, nImportFlags: u32) -> bool;
            ctor fn New(pInterface: crate::System::IntPtr);
            inst fn ReloadFromDisk(configFile: crate::OVR::OpenVR::EChaperoneConfigFile);
            inst fn RevertWorkingCopy();
            inst fn SetWorkingCollisionBoundsInfo(pQuadsBuffer: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::HmdQuad_t>>);
            inst fn SetWorkingCollisionBoundsTagsInfo(pTagsBuffer: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn SetWorkingPhysicalBoundsInfo(pQuadsBuffer: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::HmdQuad_t>>) -> bool;
            inst fn SetWorkingPlayAreaSize(sizeX: f32, sizeZ: f32);
            inst fn SetWorkingSeatedZeroPoseToRawTrackingPose(pMatSeatedZeroPoseToRawTrackingPose: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>);
            inst fn SetWorkingStandingZeroPoseToRawTrackingPose(pMatStandingZeroPoseToRawTrackingPose: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>);
            inst fn _ctor(pInterface: crate::System::IntPtr) = ".ctor";
        }
    }
}
