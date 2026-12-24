use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ResizablePanel")]
cordl_type! {
    #[il2cpp("", "ResizablePanel", feature = "ResizablePanel")]
    class ResizablePanel: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _rectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _tweeningManager: __il::Gc<crate::Tweening::TimeTweeningManager>,
            pub _resizeTween: __il::Gc<crate::Tweening::Vector2Tween>,
        }
        methods {
            ctor fn New();
            inst fn OnDestroy();
            inst fn Resize(_cordl_size: crate::UnityEngine::Vector2, duration: f32);
            inst fn SetSize(_cordl_size: crate::UnityEngine::Vector2);
            inst fn _ctor() = ".ctor";
        }
    }
}
