use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperoneSetup")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperoneSetup", feature = "OVR+OpenVR+IVRChaperoneSetup")]
    struct IVRChaperoneSetup {
        fields {
            pub CommitWorkingCopy: __il::Gc<crate::OVR::OpenVR::IVRChaperoneSetup__CommitWorkingCopy>,
            pub RevertWorkingCopy: __il::Gc<crate::OVR::OpenVR::IVRChaperoneSetup__RevertWorkingCopy>,
            pub GetWorkingPlayAreaSize: __il::Gc<crate::OVR::OpenVR::IVRChaperoneSetup__GetWorkingPlayAreaSize>,
            pub GetWorkingPlayAreaRect: __il::Gc<crate::OVR::OpenVR::IVRChaperoneSetup__GetWorkingPlayAreaRect>,
            pub GetWorkingCollisionBoundsInfo: __il::Gc<crate::OVR::OpenVR::IVRChaperoneSetup__GetWorkingCollisionBoundsInfo>,
            pub GetLiveCollisionBoundsInfo: __il::Gc<crate::OVR::OpenVR::IVRChaperoneSetup__GetLiveCollisionBoundsInfo>,
            pub GetWorkingSeatedZeroPoseToRawTrackingPose: __il::Gc<crate::OVR::OpenVR::IVRChaperoneSetup__GetWorkingSeatedZeroPoseToRawTrackingPose>,
            pub GetWorkingStandingZeroPoseToRawTrackingPose: __il::Gc<crate::OVR::OpenVR::IVRChaperoneSetup__GetWorkingStandingZeroPoseToRawTrackingPose>,
            pub SetWorkingPlayAreaSize: __il::Gc<crate::OVR::OpenVR::IVRChaperoneSetup__SetWorkingPlayAreaSize>,
            pub SetWorkingCollisionBoundsInfo: __il::Gc<crate::OVR::OpenVR::IVRChaperoneSetup__SetWorkingCollisionBoundsInfo>,
            pub SetWorkingSeatedZeroPoseToRawTrackingPose: __il::Gc<crate::OVR::OpenVR::IVRChaperoneSetup__SetWorkingSeatedZeroPoseToRawTrackingPose>,
            pub SetWorkingStandingZeroPoseToRawTrackingPose: __il::Gc<crate::OVR::OpenVR::IVRChaperoneSetup__SetWorkingStandingZeroPoseToRawTrackingPose>,
            pub ReloadFromDisk: __il::Gc<crate::OVR::OpenVR::IVRChaperoneSetup__ReloadFromDisk>,
            pub GetLiveSeatedZeroPoseToRawTrackingPose: __il::Gc<crate::OVR::OpenVR::IVRChaperoneSetup__GetLiveSeatedZeroPoseToRawTrackingPose>,
            pub SetWorkingCollisionBoundsTagsInfo: __il::Gc<crate::OVR::OpenVR::IVRChaperoneSetup__SetWorkingCollisionBoundsTagsInfo>,
            pub GetLiveCollisionBoundsTagsInfo: __il::Gc<crate::OVR::OpenVR::IVRChaperoneSetup__GetLiveCollisionBoundsTagsInfo>,
            pub SetWorkingPhysicalBoundsInfo: __il::Gc<crate::OVR::OpenVR::IVRChaperoneSetup__SetWorkingPhysicalBoundsInfo>,
            pub GetLivePhysicalBoundsInfo: __il::Gc<crate::OVR::OpenVR::IVRChaperoneSetup__GetLivePhysicalBoundsInfo>,
            pub ExportLiveToBuffer: __il::Gc<crate::OVR::OpenVR::IVRChaperoneSetup__ExportLiveToBuffer>,
            pub ImportFromBufferToWorking: __il::Gc<crate::OVR::OpenVR::IVRChaperoneSetup__ImportFromBufferToWorking>,
        }
        types {
            #[cfg(feature = "OVR+OpenVR+IVRChaperoneSetup+_CommitWorkingCopy")]
            pub _CommitWorkingCopy = crate::OVR::OpenVR::IVRChaperoneSetup__CommitWorkingCopy;
            #[cfg(feature = "OVR+OpenVR+IVRChaperoneSetup+_ExportLiveToBuffer")]
            pub _ExportLiveToBuffer = crate::OVR::OpenVR::IVRChaperoneSetup__ExportLiveToBuffer;
            #[cfg(feature = "OVR+OpenVR+IVRChaperoneSetup+_GetLiveCollisionBoundsInfo")]
            pub _GetLiveCollisionBoundsInfo = crate::OVR::OpenVR::IVRChaperoneSetup__GetLiveCollisionBoundsInfo;
            #[cfg(feature = "OVR+OpenVR+IVRChaperoneSetup+_GetLiveCollisionBoundsTagsInfo")]
            pub _GetLiveCollisionBoundsTagsInfo = crate::OVR::OpenVR::IVRChaperoneSetup__GetLiveCollisionBoundsTagsInfo;
            #[cfg(feature = "OVR+OpenVR+IVRChaperoneSetup+_GetLivePhysicalBoundsInfo")]
            pub _GetLivePhysicalBoundsInfo = crate::OVR::OpenVR::IVRChaperoneSetup__GetLivePhysicalBoundsInfo;
            #[cfg(feature = "OVR+OpenVR+IVRChaperoneSetup+_GetLiveSeatedZeroPoseToRawTrackingPose")]
            pub _GetLiveSeatedZeroPoseToRawTrackingPose = crate::OVR::OpenVR::IVRChaperoneSetup__GetLiveSeatedZeroPoseToRawTrackingPose;
            #[cfg(feature = "OVR+OpenVR+IVRChaperoneSetup+_GetWorkingCollisionBoundsInfo")]
            pub _GetWorkingCollisionBoundsInfo = crate::OVR::OpenVR::IVRChaperoneSetup__GetWorkingCollisionBoundsInfo;
            #[cfg(feature = "OVR+OpenVR+IVRChaperoneSetup+_GetWorkingPlayAreaRect")]
            pub _GetWorkingPlayAreaRect = crate::OVR::OpenVR::IVRChaperoneSetup__GetWorkingPlayAreaRect;
            #[cfg(feature = "OVR+OpenVR+IVRChaperoneSetup+_GetWorkingPlayAreaSize")]
            pub _GetWorkingPlayAreaSize = crate::OVR::OpenVR::IVRChaperoneSetup__GetWorkingPlayAreaSize;
            #[cfg(feature = "OVR+OpenVR+IVRChaperoneSetup+_GetWorkingSeatedZeroPoseToRawTrackingPose")]
            pub _GetWorkingSeatedZeroPoseToRawTrackingPose = crate::OVR::OpenVR::IVRChaperoneSetup__GetWorkingSeatedZeroPoseToRawTrackingPose;
            #[cfg(feature = "OVR+OpenVR+IVRChaperoneSetup+_GetWorkingStandingZeroPoseToRawTrackingPose")]
            pub _GetWorkingStandingZeroPoseToRawTrackingPose = crate::OVR::OpenVR::IVRChaperoneSetup__GetWorkingStandingZeroPoseToRawTrackingPose;
            #[cfg(feature = "OVR+OpenVR+IVRChaperoneSetup+_ImportFromBufferToWorking")]
            pub _ImportFromBufferToWorking = crate::OVR::OpenVR::IVRChaperoneSetup__ImportFromBufferToWorking;
            #[cfg(feature = "OVR+OpenVR+IVRChaperoneSetup+_ReloadFromDisk")]
            pub _ReloadFromDisk = crate::OVR::OpenVR::IVRChaperoneSetup__ReloadFromDisk;
            #[cfg(feature = "OVR+OpenVR+IVRChaperoneSetup+_RevertWorkingCopy")]
            pub _RevertWorkingCopy = crate::OVR::OpenVR::IVRChaperoneSetup__RevertWorkingCopy;
            #[cfg(feature = "OVR+OpenVR+IVRChaperoneSetup+_SetWorkingCollisionBoundsInfo")]
            pub _SetWorkingCollisionBoundsInfo = crate::OVR::OpenVR::IVRChaperoneSetup__SetWorkingCollisionBoundsInfo;
            #[cfg(feature = "OVR+OpenVR+IVRChaperoneSetup+_SetWorkingCollisionBoundsTagsInfo")]
            pub _SetWorkingCollisionBoundsTagsInfo = crate::OVR::OpenVR::IVRChaperoneSetup__SetWorkingCollisionBoundsTagsInfo;
            #[cfg(feature = "OVR+OpenVR+IVRChaperoneSetup+_SetWorkingPhysicalBoundsInfo")]
            pub _SetWorkingPhysicalBoundsInfo = crate::OVR::OpenVR::IVRChaperoneSetup__SetWorkingPhysicalBoundsInfo;
            #[cfg(feature = "OVR+OpenVR+IVRChaperoneSetup+_SetWorkingPlayAreaSize")]
            pub _SetWorkingPlayAreaSize = crate::OVR::OpenVR::IVRChaperoneSetup__SetWorkingPlayAreaSize;
            #[cfg(feature = "OVR+OpenVR+IVRChaperoneSetup+_SetWorkingSeatedZeroPoseToRawTrackingPose")]
            pub _SetWorkingSeatedZeroPoseToRawTrackingPose = crate::OVR::OpenVR::IVRChaperoneSetup__SetWorkingSeatedZeroPoseToRawTrackingPose;
            #[cfg(feature = "OVR+OpenVR+IVRChaperoneSetup+_SetWorkingStandingZeroPoseToRawTrackingPose")]
            pub _SetWorkingStandingZeroPoseToRawTrackingPose = crate::OVR::OpenVR::IVRChaperoneSetup__SetWorkingStandingZeroPoseToRawTrackingPose;
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperoneSetup+_CommitWorkingCopy")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperoneSetup/_CommitWorkingCopy", feature = "OVR+OpenVR+IVRChaperoneSetup+_CommitWorkingCopy")]
    class IVRChaperoneSetup__CommitWorkingCopy: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(configFile: crate::OVR::OpenVR::EChaperoneConfigFile, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(configFile: crate::OVR::OpenVR::EChaperoneConfigFile) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperoneSetup+_ExportLiveToBuffer")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperoneSetup/_ExportLiveToBuffer", feature = "OVR+OpenVR+IVRChaperoneSetup+_ExportLiveToBuffer")]
    class IVRChaperoneSetup__ExportLiveToBuffer: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pBuffer: __il::Gc<crate::System::Text::StringBuilder>, pnBufferLength: __il::ByRefMut<u32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pnBufferLength: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pBuffer: __il::Gc<crate::System::Text::StringBuilder>, pnBufferLength: __il::ByRefMut<u32>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperoneSetup+_GetLiveCollisionBoundsInfo")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperoneSetup/_GetLiveCollisionBoundsInfo", feature = "OVR+OpenVR+IVRChaperoneSetup+_GetLiveCollisionBoundsInfo")]
    class IVRChaperoneSetup__GetLiveCollisionBoundsInfo: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pQuadsBuffer: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::HmdQuad_t>>, punQuadsCount: __il::ByRefMut<u32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(punQuadsCount: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pQuadsBuffer: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::HmdQuad_t>>, punQuadsCount: __il::ByRefMut<u32>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperoneSetup+_GetLiveCollisionBoundsTagsInfo")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperoneSetup/_GetLiveCollisionBoundsTagsInfo", feature = "OVR+OpenVR+IVRChaperoneSetup+_GetLiveCollisionBoundsTagsInfo")]
    class IVRChaperoneSetup__GetLiveCollisionBoundsTagsInfo: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pTagsBuffer: __il::Gc<__il::Il2CppArray<u8>>, punTagCount: __il::ByRefMut<u32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(punTagCount: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pTagsBuffer: __il::Gc<__il::Il2CppArray<u8>>, punTagCount: __il::ByRefMut<u32>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperoneSetup+_GetLivePhysicalBoundsInfo")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperoneSetup/_GetLivePhysicalBoundsInfo", feature = "OVR+OpenVR+IVRChaperoneSetup+_GetLivePhysicalBoundsInfo")]
    class IVRChaperoneSetup__GetLivePhysicalBoundsInfo: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pQuadsBuffer: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::HmdQuad_t>>, punQuadsCount: __il::ByRefMut<u32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(punQuadsCount: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pQuadsBuffer: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::HmdQuad_t>>, punQuadsCount: __il::ByRefMut<u32>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperoneSetup+_GetLiveSeatedZeroPoseToRawTrackingPose")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperoneSetup/_GetLiveSeatedZeroPoseToRawTrackingPose", feature = "OVR+OpenVR+IVRChaperoneSetup+_GetLiveSeatedZeroPoseToRawTrackingPose")]
    class IVRChaperoneSetup__GetLiveSeatedZeroPoseToRawTrackingPose: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pmatSeatedZeroPoseToRawTrackingPose: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pmatSeatedZeroPoseToRawTrackingPose: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pmatSeatedZeroPoseToRawTrackingPose: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperoneSetup+_GetWorkingCollisionBoundsInfo")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperoneSetup/_GetWorkingCollisionBoundsInfo", feature = "OVR+OpenVR+IVRChaperoneSetup+_GetWorkingCollisionBoundsInfo")]
    class IVRChaperoneSetup__GetWorkingCollisionBoundsInfo: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pQuadsBuffer: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::HmdQuad_t>>, punQuadsCount: __il::ByRefMut<u32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(punQuadsCount: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pQuadsBuffer: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::HmdQuad_t>>, punQuadsCount: __il::ByRefMut<u32>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperoneSetup+_GetWorkingPlayAreaRect")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperoneSetup/_GetWorkingPlayAreaRect", feature = "OVR+OpenVR+IVRChaperoneSetup+_GetWorkingPlayAreaRect")]
    class IVRChaperoneSetup__GetWorkingPlayAreaRect: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(rect: __il::ByRefMut<crate::OVR::OpenVR::HmdQuad_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(rect: __il::ByRefMut<crate::OVR::OpenVR::HmdQuad_t>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(rect: __il::ByRefMut<crate::OVR::OpenVR::HmdQuad_t>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperoneSetup+_GetWorkingPlayAreaSize")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperoneSetup/_GetWorkingPlayAreaSize", feature = "OVR+OpenVR+IVRChaperoneSetup+_GetWorkingPlayAreaSize")]
    class IVRChaperoneSetup__GetWorkingPlayAreaSize: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pSizeX: __il::ByRefMut<f32>, pSizeZ: __il::ByRefMut<f32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pSizeX: __il::ByRefMut<f32>, pSizeZ: __il::ByRefMut<f32>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pSizeX: __il::ByRefMut<f32>, pSizeZ: __il::ByRefMut<f32>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_OVR+OpenVR+IVRChaperoneSetup+_GetWorkingSeatedZeroPoseToRawTrackingPose"
)]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperoneSetup/_GetWorkingSeatedZeroPoseToRawTrackingPose", feature = "OVR+OpenVR+IVRChaperoneSetup+_GetWorkingSeatedZeroPoseToRawTrackingPose")]
    class IVRChaperoneSetup__GetWorkingSeatedZeroPoseToRawTrackingPose: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pmatSeatedZeroPoseToRawTrackingPose: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pmatSeatedZeroPoseToRawTrackingPose: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pmatSeatedZeroPoseToRawTrackingPose: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_OVR+OpenVR+IVRChaperoneSetup+_GetWorkingStandingZeroPoseToRawTrackingPose"
)]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperoneSetup/_GetWorkingStandingZeroPoseToRawTrackingPose", feature = "OVR+OpenVR+IVRChaperoneSetup+_GetWorkingStandingZeroPoseToRawTrackingPose")]
    class IVRChaperoneSetup__GetWorkingStandingZeroPoseToRawTrackingPose: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pmatStandingZeroPoseToRawTrackingPose: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pmatStandingZeroPoseToRawTrackingPose: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pmatStandingZeroPoseToRawTrackingPose: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperoneSetup+_ImportFromBufferToWorking")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperoneSetup/_ImportFromBufferToWorking", feature = "OVR+OpenVR+IVRChaperoneSetup+_ImportFromBufferToWorking")]
    class IVRChaperoneSetup__ImportFromBufferToWorking: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pBuffer: __il::Gc<__il::Il2CppString>, nImportFlags: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pBuffer: __il::Gc<__il::Il2CppString>, nImportFlags: u32) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperoneSetup+_ReloadFromDisk")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperoneSetup/_ReloadFromDisk", feature = "OVR+OpenVR+IVRChaperoneSetup+_ReloadFromDisk")]
    class IVRChaperoneSetup__ReloadFromDisk: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(configFile: crate::OVR::OpenVR::EChaperoneConfigFile, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(configFile: crate::OVR::OpenVR::EChaperoneConfigFile);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperoneSetup+_RevertWorkingCopy")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperoneSetup/_RevertWorkingCopy", feature = "OVR+OpenVR+IVRChaperoneSetup+_RevertWorkingCopy")]
    class IVRChaperoneSetup__RevertWorkingCopy: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperoneSetup+_SetWorkingCollisionBoundsInfo")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperoneSetup/_SetWorkingCollisionBoundsInfo", feature = "OVR+OpenVR+IVRChaperoneSetup+_SetWorkingCollisionBoundsInfo")]
    class IVRChaperoneSetup__SetWorkingCollisionBoundsInfo: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pQuadsBuffer: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::HmdQuad_t>>, unQuadsCount: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pQuadsBuffer: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::HmdQuad_t>>, unQuadsCount: u32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperoneSetup+_SetWorkingCollisionBoundsTagsInfo")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperoneSetup/_SetWorkingCollisionBoundsTagsInfo", feature = "OVR+OpenVR+IVRChaperoneSetup+_SetWorkingCollisionBoundsTagsInfo")]
    class IVRChaperoneSetup__SetWorkingCollisionBoundsTagsInfo: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pTagsBuffer: __il::Gc<__il::Il2CppArray<u8>>, unTagCount: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pTagsBuffer: __il::Gc<__il::Il2CppArray<u8>>, unTagCount: u32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperoneSetup+_SetWorkingPhysicalBoundsInfo")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperoneSetup/_SetWorkingPhysicalBoundsInfo", feature = "OVR+OpenVR+IVRChaperoneSetup+_SetWorkingPhysicalBoundsInfo")]
    class IVRChaperoneSetup__SetWorkingPhysicalBoundsInfo: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pQuadsBuffer: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::HmdQuad_t>>, unQuadsCount: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pQuadsBuffer: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::HmdQuad_t>>, unQuadsCount: u32) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRChaperoneSetup+_SetWorkingPlayAreaSize")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperoneSetup/_SetWorkingPlayAreaSize", feature = "OVR+OpenVR+IVRChaperoneSetup+_SetWorkingPlayAreaSize")]
    class IVRChaperoneSetup__SetWorkingPlayAreaSize: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(sizeX: f32, sizeZ: f32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(sizeX: f32, sizeZ: f32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_OVR+OpenVR+IVRChaperoneSetup+_SetWorkingSeatedZeroPoseToRawTrackingPose"
)]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperoneSetup/_SetWorkingSeatedZeroPoseToRawTrackingPose", feature = "OVR+OpenVR+IVRChaperoneSetup+_SetWorkingSeatedZeroPoseToRawTrackingPose")]
    class IVRChaperoneSetup__SetWorkingSeatedZeroPoseToRawTrackingPose: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pMatSeatedZeroPoseToRawTrackingPose: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pMatSeatedZeroPoseToRawTrackingPose: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pMatSeatedZeroPoseToRawTrackingPose: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_OVR+OpenVR+IVRChaperoneSetup+_SetWorkingStandingZeroPoseToRawTrackingPose"
)]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRChaperoneSetup/_SetWorkingStandingZeroPoseToRawTrackingPose", feature = "OVR+OpenVR+IVRChaperoneSetup+_SetWorkingStandingZeroPoseToRawTrackingPose")]
    class IVRChaperoneSetup__SetWorkingStandingZeroPoseToRawTrackingPose: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pMatStandingZeroPoseToRawTrackingPose: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pMatStandingZeroPoseToRawTrackingPose: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pMatStandingZeroPoseToRawTrackingPose: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
