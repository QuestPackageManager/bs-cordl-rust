use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MetaXRSpaceWarp")]
cordl_type! {
    #[il2cpp("Meta.XR", "MetaXRSpaceWarp", feature = "Meta+XR+MetaXRSpaceWarp")]
    class MetaXRSpaceWarp: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature, marker = UnityObject {
        consts {
            extensionList: &'static str = "XR_FB_space_warp";
            featureId: &'static str = "com.meta.openxr.feature.spacewarp";
        }
        methods {
            static fn MetaSetAppSpacePosition(x: f32, y: f32, z: f32);
            static fn MetaSetAppSpaceRotation(x: f32, y: f32, z: f32, w: f32);
            static fn MetaSetSpaceWarp(enabled: bool);
            ctor fn New();
            static fn SetAppSpacePosition(x: f32, y: f32, z: f32);
            static fn SetAppSpaceRotation(x: f32, y: f32, z: f32, w: f32);
            static fn SetSpaceWarp(enabled: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
