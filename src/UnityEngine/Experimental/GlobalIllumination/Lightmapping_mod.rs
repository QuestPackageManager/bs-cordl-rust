use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+GlobalIllumination+Lightmapping")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.GlobalIllumination", "Lightmapping", feature = "UnityEngine+Experimental+GlobalIllumination+Lightmapping")]
    class Lightmapping: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Experimental+GlobalIllumination+Lightmapping+RequestLightsDelegate")]
            pub RequestLightsDelegate = crate::UnityEngine::Experimental::GlobalIllumination::Lightmapping_RequestLightsDelegate;
        }
        methods {
            static fn GetDelegate() -> __il::Gc<crate::UnityEngine::Experimental::GlobalIllumination::Lightmapping_RequestLightsDelegate>;
            static fn RequestLights(lights: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Light>>>, outLightsPtr: crate::System::IntPtr, outLightsCount: i32);
            static fn ResetDelegate();
            static fn SetDelegate(del: __il::Gc<crate::UnityEngine::Experimental::GlobalIllumination::Lightmapping_RequestLightsDelegate>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Experimental+GlobalIllumination+Lightmapping+RequestLightsDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.GlobalIllumination", "Lightmapping/RequestLightsDelegate", feature = "UnityEngine+Experimental+GlobalIllumination+Lightmapping+RequestLightsDelegate")]
    class Lightmapping_RequestLightsDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(requests: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Light>>>, lightsOutput: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Experimental::GlobalIllumination::LightDataGI>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
