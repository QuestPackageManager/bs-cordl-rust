use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+XRGraphicsAutomatedTests")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "XRGraphicsAutomatedTests", feature = "UnityEngine+Rendering+XRGraphicsAutomatedTests")]
    class XRGraphicsAutomatedTests: __il::Il2CppObject {
        methods {
            static fn OverrideLayout(layout: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRLayout>, camera: __il::Gc<crate::UnityEngine::Camera>);
            static fn get_activatedFromCommandLine() -> bool;
            static fn get_enabled() -> bool;
            static fn set_enabled(value: bool);
        }
    }
}
