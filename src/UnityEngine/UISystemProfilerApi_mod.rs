use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UISystemProfilerApi")]
cordl_type! {
    #[il2cpp("UnityEngine", "UISystemProfilerApi", feature = "UnityEngine+UISystemProfilerApi")]
    class UISystemProfilerApi: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+UISystemProfilerApi+SampleType")]
            pub SampleType = crate::UnityEngine::UISystemProfilerApi_SampleType;
        }
        methods {
            static fn AddMarker(name: __il::Gc<__il::Il2CppString>, obj: __il::Gc<crate::UnityEngine::Object>);
            static fn AddMarker_Injected(name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, obj: crate::System::IntPtr);
            static fn BeginSample(_cordl_type: crate::UnityEngine::UISystemProfilerApi_SampleType);
            static fn EndSample(_cordl_type: crate::UnityEngine::UISystemProfilerApi_SampleType);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UISystemProfilerApi+SampleType")]
cordl_type! {
    #[il2cpp("UnityEngine", "UISystemProfilerApi/SampleType")]
    enum UISystemProfilerApi_SampleType: i32 {
        Layout = 0i32,
        Render = 1i32,
    }
}
