use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+XRMirrorView")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Rendering", "XRMirrorView", feature = "UnityEngine+Experimental+Rendering+XRMirrorView")]
    class XRMirrorView: __il::Il2CppObject {
        methods {
            static fn RenderMirrorView(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, camera: __il::Gc<crate::UnityEngine::Camera>, mat: __il::Gc<crate::UnityEngine::Material>, display: __il::Gc<__il::Il2CppObject>);
        }
    }
}
