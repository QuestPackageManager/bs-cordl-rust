use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRInput")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRInput", feature = "OVR+OpenVR+CVRInput")]
    class CVRInput: __il::Il2CppObject {
        fields {
            pub FnTable: crate::OVR::OpenVR::IVRInput,
        }
        methods {
            inst fn DecompressSkeletalBoneData(pvCompressedBuffer: crate::System::IntPtr, unCompressedBufferSize: u32, peTransformSpace: __il::ByRefMut<crate::OVR::OpenVR::EVRSkeletalTransformSpace>, pTransformArray: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::VRBoneTransform_t>>) -> crate::OVR::OpenVR::EVRInputError;
            inst fn GetActionHandle(pchActionName: __il::Gc<__il::Il2CppString>, pHandle: __il::ByRefMut<u64>) -> crate::OVR::OpenVR::EVRInputError;
            inst fn GetActionOrigins(actionSetHandle: u64, digitalActionHandle: u64, originsOut: __il::Gc<__il::Il2CppArray<u64>>) -> crate::OVR::OpenVR::EVRInputError;
            inst fn GetActionSetHandle(pchActionSetName: __il::Gc<__il::Il2CppString>, pHandle: __il::ByRefMut<u64>) -> crate::OVR::OpenVR::EVRInputError;
            inst fn GetAnalogActionData(action: u64, pActionData: __il::ByRefMut<crate::OVR::OpenVR::InputAnalogActionData_t>, unActionDataSize: u32, ulRestrictToDevice: u64) -> crate::OVR::OpenVR::EVRInputError;
            inst fn GetDigitalActionData(action: u64, pActionData: __il::ByRefMut<crate::OVR::OpenVR::InputDigitalActionData_t>, unActionDataSize: u32, ulRestrictToDevice: u64) -> crate::OVR::OpenVR::EVRInputError;
            inst fn GetInputSourceHandle(pchInputSourcePath: __il::Gc<__il::Il2CppString>, pHandle: __il::ByRefMut<u64>) -> crate::OVR::OpenVR::EVRInputError;
            inst fn GetOriginLocalizedName(origin: u64, pchNameArray: __il::Gc<crate::System::Text::StringBuilder>, unNameArraySize: u32) -> crate::OVR::OpenVR::EVRInputError;
            inst fn GetOriginTrackedDeviceInfo(origin: u64, pOriginInfo: __il::ByRefMut<crate::OVR::OpenVR::InputOriginInfo_t>, unOriginInfoSize: u32) -> crate::OVR::OpenVR::EVRInputError;
            inst fn GetPoseActionData(action: u64, eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, fPredictedSecondsFromNow: f32, pActionData: __il::ByRefMut<crate::OVR::OpenVR::InputPoseActionData_t>, unActionDataSize: u32, ulRestrictToDevice: u64) -> crate::OVR::OpenVR::EVRInputError;
            inst fn GetSkeletalActionData(action: u64, pActionData: __il::ByRefMut<crate::OVR::OpenVR::InputSkeletalActionData_t>, unActionDataSize: u32, ulRestrictToDevice: u64) -> crate::OVR::OpenVR::EVRInputError;
            inst fn GetSkeletalBoneData(action: u64, eTransformSpace: crate::OVR::OpenVR::EVRSkeletalTransformSpace, eMotionRange: crate::OVR::OpenVR::EVRSkeletalMotionRange, pTransformArray: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::VRBoneTransform_t>>, ulRestrictToDevice: u64) -> crate::OVR::OpenVR::EVRInputError;
            inst fn GetSkeletalBoneDataCompressed(action: u64, eTransformSpace: crate::OVR::OpenVR::EVRSkeletalTransformSpace, eMotionRange: crate::OVR::OpenVR::EVRSkeletalMotionRange, pvCompressedData: crate::System::IntPtr, unCompressedSize: u32, punRequiredCompressedSize: __il::ByRefMut<u32>, ulRestrictToDevice: u64) -> crate::OVR::OpenVR::EVRInputError;
            ctor fn New(pInterface: crate::System::IntPtr);
            inst fn SetActionManifestPath(pchActionManifestPath: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRInputError;
            inst fn ShowActionOrigins(actionSetHandle: u64, ulActionHandle: u64) -> crate::OVR::OpenVR::EVRInputError;
            inst fn ShowBindingsForActionSet(pSets: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::VRActiveActionSet_t>>, unSizeOfVRSelectedActionSet_t: u32, originToHighlight: u64) -> crate::OVR::OpenVR::EVRInputError;
            inst fn TriggerHapticVibrationAction(action: u64, fStartSecondsFromNow: f32, fDurationSeconds: f32, fFrequency: f32, fAmplitude: f32, ulRestrictToDevice: u64) -> crate::OVR::OpenVR::EVRInputError;
            inst fn UpdateActionState(pSets: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::VRActiveActionSet_t>>, unSizeOfVRSelectedActionSet_t: u32) -> crate::OVR::OpenVR::EVRInputError;
            inst fn _ctor(pInterface: crate::System::IntPtr) = ".ctor";
        }
    }
}
