use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+XRLayout")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Rendering", "XRLayout", feature = "UnityEngine+Experimental+Rendering+XRLayout")]
    class XRLayout: __il::Il2CppObject {
        fields {
            pub m_ActivePasses: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<crate::UnityEngine::Camera>, __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>>>>,
        }
        methods {
            inst fn AddCamera(camera: __il::Gc<crate::UnityEngine::Camera>, enableXR: bool);
            inst fn AddPass(camera: __il::Gc<crate::UnityEngine::Camera>, xrPass: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>);
            inst fn Clear();
            inst fn GetActivePasses() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<crate::UnityEngine::Camera>, __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>>>>;
            inst fn LogDebugInfo();
            ctor fn New();
            inst fn ReconfigurePass(xrPass: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>, camera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn _ctor() = ".ctor";
        }
    }
}
