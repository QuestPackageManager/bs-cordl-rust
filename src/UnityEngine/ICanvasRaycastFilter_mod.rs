use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ICanvasRaycastFilter")]
cordl_type! {
    #[il2cpp("UnityEngine", "ICanvasRaycastFilter", feature = "UnityEngine+ICanvasRaycastFilter")]
    interface ICanvasRaycastFilter, contract = ICanvasRaycastFilter_Methods {
        methods {
            virtual(0) fn IsRaycastLocationValid(sp: crate::UnityEngine::Vector2, eventCamera: __il::Gc<crate::UnityEngine::Camera>) -> bool;
        }
    }
}
