use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRInput")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRInput", feature = "OVR+OpenVR+IVRInput")]
    struct IVRInput {
        fields {
            pub SetActionManifestPath: __il::Gc<crate::OVR::OpenVR::IVRInput__SetActionManifestPath>,
            pub GetActionSetHandle: __il::Gc<crate::OVR::OpenVR::IVRInput__GetActionSetHandle>,
            pub GetActionHandle: __il::Gc<crate::OVR::OpenVR::IVRInput__GetActionHandle>,
            pub GetInputSourceHandle: __il::Gc<crate::OVR::OpenVR::IVRInput__GetInputSourceHandle>,
            pub UpdateActionState: __il::Gc<crate::OVR::OpenVR::IVRInput__UpdateActionState>,
            pub GetDigitalActionData: __il::Gc<crate::OVR::OpenVR::IVRInput__GetDigitalActionData>,
            pub GetAnalogActionData: __il::Gc<crate::OVR::OpenVR::IVRInput__GetAnalogActionData>,
            pub GetPoseActionData: __il::Gc<crate::OVR::OpenVR::IVRInput__GetPoseActionData>,
            pub GetSkeletalActionData: __il::Gc<crate::OVR::OpenVR::IVRInput__GetSkeletalActionData>,
            pub GetSkeletalBoneData: __il::Gc<crate::OVR::OpenVR::IVRInput__GetSkeletalBoneData>,
            pub GetSkeletalBoneDataCompressed: __il::Gc<crate::OVR::OpenVR::IVRInput__GetSkeletalBoneDataCompressed>,
            pub DecompressSkeletalBoneData: __il::Gc<crate::OVR::OpenVR::IVRInput__DecompressSkeletalBoneData>,
            pub TriggerHapticVibrationAction: __il::Gc<crate::OVR::OpenVR::IVRInput__TriggerHapticVibrationAction>,
            pub GetActionOrigins: __il::Gc<crate::OVR::OpenVR::IVRInput__GetActionOrigins>,
            pub GetOriginLocalizedName: __il::Gc<crate::OVR::OpenVR::IVRInput__GetOriginLocalizedName>,
            pub GetOriginTrackedDeviceInfo: __il::Gc<crate::OVR::OpenVR::IVRInput__GetOriginTrackedDeviceInfo>,
            pub ShowActionOrigins: __il::Gc<crate::OVR::OpenVR::IVRInput__ShowActionOrigins>,
            pub ShowBindingsForActionSet: __il::Gc<crate::OVR::OpenVR::IVRInput__ShowBindingsForActionSet>,
        }
        types {
            #[cfg(feature = "OVR+OpenVR+IVRInput+_DecompressSkeletalBoneData")]
            pub _DecompressSkeletalBoneData = crate::OVR::OpenVR::IVRInput__DecompressSkeletalBoneData;
            #[cfg(feature = "OVR+OpenVR+IVRInput+_GetActionHandle")]
            pub _GetActionHandle = crate::OVR::OpenVR::IVRInput__GetActionHandle;
            #[cfg(feature = "OVR+OpenVR+IVRInput+_GetActionOrigins")]
            pub _GetActionOrigins = crate::OVR::OpenVR::IVRInput__GetActionOrigins;
            #[cfg(feature = "OVR+OpenVR+IVRInput+_GetActionSetHandle")]
            pub _GetActionSetHandle = crate::OVR::OpenVR::IVRInput__GetActionSetHandle;
            #[cfg(feature = "OVR+OpenVR+IVRInput+_GetAnalogActionData")]
            pub _GetAnalogActionData = crate::OVR::OpenVR::IVRInput__GetAnalogActionData;
            #[cfg(feature = "OVR+OpenVR+IVRInput+_GetDigitalActionData")]
            pub _GetDigitalActionData = crate::OVR::OpenVR::IVRInput__GetDigitalActionData;
            #[cfg(feature = "OVR+OpenVR+IVRInput+_GetInputSourceHandle")]
            pub _GetInputSourceHandle = crate::OVR::OpenVR::IVRInput__GetInputSourceHandle;
            #[cfg(feature = "OVR+OpenVR+IVRInput+_GetOriginLocalizedName")]
            pub _GetOriginLocalizedName = crate::OVR::OpenVR::IVRInput__GetOriginLocalizedName;
            #[cfg(feature = "OVR+OpenVR+IVRInput+_GetOriginTrackedDeviceInfo")]
            pub _GetOriginTrackedDeviceInfo = crate::OVR::OpenVR::IVRInput__GetOriginTrackedDeviceInfo;
            #[cfg(feature = "OVR+OpenVR+IVRInput+_GetPoseActionData")]
            pub _GetPoseActionData = crate::OVR::OpenVR::IVRInput__GetPoseActionData;
            #[cfg(feature = "OVR+OpenVR+IVRInput+_GetSkeletalActionData")]
            pub _GetSkeletalActionData = crate::OVR::OpenVR::IVRInput__GetSkeletalActionData;
            #[cfg(feature = "OVR+OpenVR+IVRInput+_GetSkeletalBoneData")]
            pub _GetSkeletalBoneData = crate::OVR::OpenVR::IVRInput__GetSkeletalBoneData;
            #[cfg(feature = "OVR+OpenVR+IVRInput+_GetSkeletalBoneDataCompressed")]
            pub _GetSkeletalBoneDataCompressed = crate::OVR::OpenVR::IVRInput__GetSkeletalBoneDataCompressed;
            #[cfg(feature = "OVR+OpenVR+IVRInput+_SetActionManifestPath")]
            pub _SetActionManifestPath = crate::OVR::OpenVR::IVRInput__SetActionManifestPath;
            #[cfg(feature = "OVR+OpenVR+IVRInput+_ShowActionOrigins")]
            pub _ShowActionOrigins = crate::OVR::OpenVR::IVRInput__ShowActionOrigins;
            #[cfg(feature = "OVR+OpenVR+IVRInput+_ShowBindingsForActionSet")]
            pub _ShowBindingsForActionSet = crate::OVR::OpenVR::IVRInput__ShowBindingsForActionSet;
            #[cfg(feature = "OVR+OpenVR+IVRInput+_TriggerHapticVibrationAction")]
            pub _TriggerHapticVibrationAction = crate::OVR::OpenVR::IVRInput__TriggerHapticVibrationAction;
            #[cfg(feature = "OVR+OpenVR+IVRInput+_UpdateActionState")]
            pub _UpdateActionState = crate::OVR::OpenVR::IVRInput__UpdateActionState;
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRInput+_DecompressSkeletalBoneData")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRInput/_DecompressSkeletalBoneData", feature = "OVR+OpenVR+IVRInput+_DecompressSkeletalBoneData")]
    class IVRInput__DecompressSkeletalBoneData: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pvCompressedBuffer: crate::System::IntPtr, unCompressedBufferSize: u32, peTransformSpace: __il::ByRefMut<crate::OVR::OpenVR::EVRSkeletalTransformSpace>, pTransformArray: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::VRBoneTransform_t>>, unTransformArrayCount: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(peTransformSpace: __il::ByRefMut<crate::OVR::OpenVR::EVRSkeletalTransformSpace>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRInputError;
            virtual(13) fn Invoke(pvCompressedBuffer: crate::System::IntPtr, unCompressedBufferSize: u32, peTransformSpace: __il::ByRefMut<crate::OVR::OpenVR::EVRSkeletalTransformSpace>, pTransformArray: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::VRBoneTransform_t>>, unTransformArrayCount: u32) -> crate::OVR::OpenVR::EVRInputError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRInput+_GetActionHandle")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRInput/_GetActionHandle", feature = "OVR+OpenVR+IVRInput+_GetActionHandle")]
    class IVRInput__GetActionHandle: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchActionName: __il::Gc<__il::Il2CppString>, pHandle: __il::ByRefMut<u64>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pHandle: __il::ByRefMut<u64>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRInputError;
            virtual(13) fn Invoke(pchActionName: __il::Gc<__il::Il2CppString>, pHandle: __il::ByRefMut<u64>) -> crate::OVR::OpenVR::EVRInputError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRInput+_GetActionOrigins")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRInput/_GetActionOrigins", feature = "OVR+OpenVR+IVRInput+_GetActionOrigins")]
    class IVRInput__GetActionOrigins: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(actionSetHandle: u64, digitalActionHandle: u64, originsOut: __il::Gc<__il::Il2CppArray<u64>>, originOutCount: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRInputError;
            virtual(13) fn Invoke(actionSetHandle: u64, digitalActionHandle: u64, originsOut: __il::Gc<__il::Il2CppArray<u64>>, originOutCount: u32) -> crate::OVR::OpenVR::EVRInputError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRInput+_GetActionSetHandle")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRInput/_GetActionSetHandle", feature = "OVR+OpenVR+IVRInput+_GetActionSetHandle")]
    class IVRInput__GetActionSetHandle: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchActionSetName: __il::Gc<__il::Il2CppString>, pHandle: __il::ByRefMut<u64>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pHandle: __il::ByRefMut<u64>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRInputError;
            virtual(13) fn Invoke(pchActionSetName: __il::Gc<__il::Il2CppString>, pHandle: __il::ByRefMut<u64>) -> crate::OVR::OpenVR::EVRInputError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRInput+_GetAnalogActionData")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRInput/_GetAnalogActionData", feature = "OVR+OpenVR+IVRInput+_GetAnalogActionData")]
    class IVRInput__GetAnalogActionData: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(action: u64, pActionData: __il::ByRefMut<crate::OVR::OpenVR::InputAnalogActionData_t>, unActionDataSize: u32, ulRestrictToDevice: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pActionData: __il::ByRefMut<crate::OVR::OpenVR::InputAnalogActionData_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRInputError;
            virtual(13) fn Invoke(action: u64, pActionData: __il::ByRefMut<crate::OVR::OpenVR::InputAnalogActionData_t>, unActionDataSize: u32, ulRestrictToDevice: u64) -> crate::OVR::OpenVR::EVRInputError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRInput+_GetDigitalActionData")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRInput/_GetDigitalActionData", feature = "OVR+OpenVR+IVRInput+_GetDigitalActionData")]
    class IVRInput__GetDigitalActionData: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(action: u64, pActionData: __il::ByRefMut<crate::OVR::OpenVR::InputDigitalActionData_t>, unActionDataSize: u32, ulRestrictToDevice: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pActionData: __il::ByRefMut<crate::OVR::OpenVR::InputDigitalActionData_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRInputError;
            virtual(13) fn Invoke(action: u64, pActionData: __il::ByRefMut<crate::OVR::OpenVR::InputDigitalActionData_t>, unActionDataSize: u32, ulRestrictToDevice: u64) -> crate::OVR::OpenVR::EVRInputError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRInput+_GetInputSourceHandle")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRInput/_GetInputSourceHandle", feature = "OVR+OpenVR+IVRInput+_GetInputSourceHandle")]
    class IVRInput__GetInputSourceHandle: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchInputSourcePath: __il::Gc<__il::Il2CppString>, pHandle: __il::ByRefMut<u64>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pHandle: __il::ByRefMut<u64>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRInputError;
            virtual(13) fn Invoke(pchInputSourcePath: __il::Gc<__il::Il2CppString>, pHandle: __il::ByRefMut<u64>) -> crate::OVR::OpenVR::EVRInputError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRInput+_GetOriginLocalizedName")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRInput/_GetOriginLocalizedName", feature = "OVR+OpenVR+IVRInput+_GetOriginLocalizedName")]
    class IVRInput__GetOriginLocalizedName: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(origin: u64, pchNameArray: __il::Gc<crate::System::Text::StringBuilder>, unNameArraySize: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRInputError;
            virtual(13) fn Invoke(origin: u64, pchNameArray: __il::Gc<crate::System::Text::StringBuilder>, unNameArraySize: u32) -> crate::OVR::OpenVR::EVRInputError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRInput+_GetOriginTrackedDeviceInfo")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRInput/_GetOriginTrackedDeviceInfo", feature = "OVR+OpenVR+IVRInput+_GetOriginTrackedDeviceInfo")]
    class IVRInput__GetOriginTrackedDeviceInfo: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(origin: u64, pOriginInfo: __il::ByRefMut<crate::OVR::OpenVR::InputOriginInfo_t>, unOriginInfoSize: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pOriginInfo: __il::ByRefMut<crate::OVR::OpenVR::InputOriginInfo_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRInputError;
            virtual(13) fn Invoke(origin: u64, pOriginInfo: __il::ByRefMut<crate::OVR::OpenVR::InputOriginInfo_t>, unOriginInfoSize: u32) -> crate::OVR::OpenVR::EVRInputError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRInput+_GetPoseActionData")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRInput/_GetPoseActionData", feature = "OVR+OpenVR+IVRInput+_GetPoseActionData")]
    class IVRInput__GetPoseActionData: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(action: u64, eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, fPredictedSecondsFromNow: f32, pActionData: __il::ByRefMut<crate::OVR::OpenVR::InputPoseActionData_t>, unActionDataSize: u32, ulRestrictToDevice: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pActionData: __il::ByRefMut<crate::OVR::OpenVR::InputPoseActionData_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRInputError;
            virtual(13) fn Invoke(action: u64, eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, fPredictedSecondsFromNow: f32, pActionData: __il::ByRefMut<crate::OVR::OpenVR::InputPoseActionData_t>, unActionDataSize: u32, ulRestrictToDevice: u64) -> crate::OVR::OpenVR::EVRInputError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRInput+_GetSkeletalActionData")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRInput/_GetSkeletalActionData", feature = "OVR+OpenVR+IVRInput+_GetSkeletalActionData")]
    class IVRInput__GetSkeletalActionData: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(action: u64, pActionData: __il::ByRefMut<crate::OVR::OpenVR::InputSkeletalActionData_t>, unActionDataSize: u32, ulRestrictToDevice: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pActionData: __il::ByRefMut<crate::OVR::OpenVR::InputSkeletalActionData_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRInputError;
            virtual(13) fn Invoke(action: u64, pActionData: __il::ByRefMut<crate::OVR::OpenVR::InputSkeletalActionData_t>, unActionDataSize: u32, ulRestrictToDevice: u64) -> crate::OVR::OpenVR::EVRInputError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRInput+_GetSkeletalBoneData")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRInput/_GetSkeletalBoneData", feature = "OVR+OpenVR+IVRInput+_GetSkeletalBoneData")]
    class IVRInput__GetSkeletalBoneData: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(action: u64, eTransformSpace: crate::OVR::OpenVR::EVRSkeletalTransformSpace, eMotionRange: crate::OVR::OpenVR::EVRSkeletalMotionRange, pTransformArray: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::VRBoneTransform_t>>, unTransformArrayCount: u32, ulRestrictToDevice: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRInputError;
            virtual(13) fn Invoke(action: u64, eTransformSpace: crate::OVR::OpenVR::EVRSkeletalTransformSpace, eMotionRange: crate::OVR::OpenVR::EVRSkeletalMotionRange, pTransformArray: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::VRBoneTransform_t>>, unTransformArrayCount: u32, ulRestrictToDevice: u64) -> crate::OVR::OpenVR::EVRInputError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRInput+_GetSkeletalBoneDataCompressed")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRInput/_GetSkeletalBoneDataCompressed", feature = "OVR+OpenVR+IVRInput+_GetSkeletalBoneDataCompressed")]
    class IVRInput__GetSkeletalBoneDataCompressed: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(action: u64, eTransformSpace: crate::OVR::OpenVR::EVRSkeletalTransformSpace, eMotionRange: crate::OVR::OpenVR::EVRSkeletalMotionRange, pvCompressedData: crate::System::IntPtr, unCompressedSize: u32, punRequiredCompressedSize: __il::ByRefMut<u32>, ulRestrictToDevice: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(punRequiredCompressedSize: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRInputError;
            virtual(13) fn Invoke(action: u64, eTransformSpace: crate::OVR::OpenVR::EVRSkeletalTransformSpace, eMotionRange: crate::OVR::OpenVR::EVRSkeletalMotionRange, pvCompressedData: crate::System::IntPtr, unCompressedSize: u32, punRequiredCompressedSize: __il::ByRefMut<u32>, ulRestrictToDevice: u64) -> crate::OVR::OpenVR::EVRInputError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRInput+_SetActionManifestPath")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRInput/_SetActionManifestPath", feature = "OVR+OpenVR+IVRInput+_SetActionManifestPath")]
    class IVRInput__SetActionManifestPath: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchActionManifestPath: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRInputError;
            virtual(13) fn Invoke(pchActionManifestPath: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRInputError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRInput+_ShowActionOrigins")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRInput/_ShowActionOrigins", feature = "OVR+OpenVR+IVRInput+_ShowActionOrigins")]
    class IVRInput__ShowActionOrigins: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(actionSetHandle: u64, ulActionHandle: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRInputError;
            virtual(13) fn Invoke(actionSetHandle: u64, ulActionHandle: u64) -> crate::OVR::OpenVR::EVRInputError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRInput+_ShowBindingsForActionSet")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRInput/_ShowBindingsForActionSet", feature = "OVR+OpenVR+IVRInput+_ShowBindingsForActionSet")]
    class IVRInput__ShowBindingsForActionSet: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pSets: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::VRActiveActionSet_t>>, unSizeOfVRSelectedActionSet_t: u32, unSetCount: u32, originToHighlight: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRInputError;
            virtual(13) fn Invoke(pSets: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::VRActiveActionSet_t>>, unSizeOfVRSelectedActionSet_t: u32, unSetCount: u32, originToHighlight: u64) -> crate::OVR::OpenVR::EVRInputError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRInput+_TriggerHapticVibrationAction")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRInput/_TriggerHapticVibrationAction", feature = "OVR+OpenVR+IVRInput+_TriggerHapticVibrationAction")]
    class IVRInput__TriggerHapticVibrationAction: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(action: u64, fStartSecondsFromNow: f32, fDurationSeconds: f32, fFrequency: f32, fAmplitude: f32, ulRestrictToDevice: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRInputError;
            virtual(13) fn Invoke(action: u64, fStartSecondsFromNow: f32, fDurationSeconds: f32, fFrequency: f32, fAmplitude: f32, ulRestrictToDevice: u64) -> crate::OVR::OpenVR::EVRInputError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRInput+_UpdateActionState")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRInput/_UpdateActionState", feature = "OVR+OpenVR+IVRInput+_UpdateActionState")]
    class IVRInput__UpdateActionState: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pSets: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::VRActiveActionSet_t>>, unSizeOfVRSelectedActionSet_t: u32, unSetCount: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRInputError;
            virtual(13) fn Invoke(pSets: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::VRActiveActionSet_t>>, unSizeOfVRSelectedActionSet_t: u32, unSetCount: u32) -> crate::OVR::OpenVR::EVRInputError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
