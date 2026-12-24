use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MetaXRFoveationFeature")]
cordl_type! {
    #[il2cpp("Meta.XR", "MetaXRFoveationFeature", feature = "Meta+XR+MetaXRFoveationFeature")]
    class MetaXRFoveationFeature: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature, marker = UnityObject {
        consts {
            extensionList: &'static str = "XR_FB_foveation XR_FB_foveation_configuration XR_FB_foveation_vulkan ";
            featureId: &'static str = "com.meta.openxr.feature.foveation";
        }
        methods {
            static fn FBGetFoveationDynamic(dynamic: __il::ByRefMut<u32>);
            static fn FBGetFoveationLevel(level: __il::ByRefMut<u32>);
            static fn FBSetFoveationLevel(session: u64, level: u32, verticalOffset: f32, dynamic: u32);
            ctor fn New();
            virtual(11) fn OnSessionCreate(xrSession: u64);
            inst fn _ctor() = ".ctor";
            static fn get_foveatedRenderingLevel() -> crate::GlobalNamespace::OVRManager_FoveatedRenderingLevel;
            static fn get_useDynamicFoveatedRendering() -> bool;
            static fn set_foveatedRenderingLevel(value: crate::GlobalNamespace::OVRManager_FoveatedRenderingLevel);
            static fn set_useDynamicFoveatedRendering(value: bool);
        }
    }
}
