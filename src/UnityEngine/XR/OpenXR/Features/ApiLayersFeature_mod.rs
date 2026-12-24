use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+ApiLayersFeature")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features", "ApiLayersFeature", feature = "UnityEngine+XR+OpenXR+Features+ApiLayersFeature")]
    class ApiLayersFeature: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature, marker = UnityObject {
        fields {
            pub m_ApiLayers: __il::Gc<crate::UnityEngine::XR::OpenXR::ApiLayers>,
        }
        consts {
            featureId: &'static str = "com.unity.openxr.feature.apilayers";
        }
        methods {
            static fn AddSupport(support: __il::Gc<crate::UnityEngine::XR::OpenXR::ApiLayers_ISupport>);
            inst fn GetEnabledApiLayers() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            virtual(4) fn HookGetInstanceProcAddr(hookGetInstanceProcAddr: crate::System::IntPtr) -> crate::System::IntPtr;
            ctor fn New();
            virtual(9) fn OnInstanceCreate(xrInstance: u64) -> bool;
            virtual(18) fn OnInstanceDestroy(xrInstance: u64);
            static fn RemoveSupport(support: __il::Gc<crate::UnityEngine::XR::OpenXR::ApiLayers_ISupport>);
            static fn SetEnabledApiLayers(apiLayerNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, arraySize: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_apiLayers() -> __il::Gc<crate::UnityEngine::XR::OpenXR::ApiLayers>;
        }
    }
}
