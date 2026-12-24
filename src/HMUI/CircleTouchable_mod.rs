use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+CircleTouchable")]
cordl_type! {
    #[il2cpp("HMUI", "CircleTouchable", feature = "HMUI+CircleTouchable")]
    class CircleTouchable: crate::HMUI::Touchable, marker = UnityObject {
        fields {
            pub _minRadius: f32,
            pub _maxRadius: f32,
            pub _containerRect: __il::Gc<crate::UnityEngine::RectTransform>,
        }
        methods {
            inst fn DrawGizmoCircle(center: crate::UnityEngine::Vector3, radius: f32, steps: i32);
            ctor fn New();
            inst fn OnDrawGizmosSelected();
            virtual(5) fn OnEnable();
            virtual(46) fn Raycast(sp: crate::UnityEngine::Vector2, eventCamera: __il::Gc<crate::UnityEngine::Camera>) -> bool;
            inst fn UpdateCachedReferences();
            inst fn _ctor() = ".ctor";
        }
    }
}
