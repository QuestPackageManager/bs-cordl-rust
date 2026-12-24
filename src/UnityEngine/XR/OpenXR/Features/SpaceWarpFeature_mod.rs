use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+SpaceWarpFeature")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features", "SpaceWarpFeature", feature = "UnityEngine+XR+OpenXR+Features+SpaceWarpFeature")]
    class SpaceWarpFeature: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature, fields_at = 0x69, marker = UnityObject {
        fields {
            pub m_UseRightHandedNDC: bool,
        }
        consts {
            k_Library: &'static str = "UnityOpenXR";
            k_OpenXRRequestedExtensions: &'static str = "XR_FB_space_warp";
            k_SpaceWarpFeatureId: &'static str = "com.unity.openxr.feature.spacewarp";
            k_UiName: &'static str = "Application SpaceWarp";
        }
        methods {
            static fn Internal_SetSpaceWarpRightHandedNDC(useRightHandedNDC: bool) -> bool;
            static fn MetaSetAppSpacePosition(x: f32, y: f32, z: f32) -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult;
            static fn MetaSetAppSpaceRotation(x: f32, y: f32, z: f32, w: f32) -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult;
            static fn MetaSetSpaceWarp(enabled: bool) -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult;
            ctor fn New();
            virtual(9) fn OnInstanceCreate(xrInstance: u64) -> bool;
            static fn SetAppSpacePosition(position: crate::UnityEngine::Vector3) -> bool;
            static fn SetAppSpaceRotation(rotation: crate::UnityEngine::Quaternion) -> bool;
            static fn SetSpaceWarp(enabled: bool) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_useRightHandedNDC() -> bool;
            inst fn set_useRightHandedNDC(value: bool);
        }
    }
}
