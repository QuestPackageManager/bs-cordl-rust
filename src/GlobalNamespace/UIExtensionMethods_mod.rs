use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UIExtensionMethods")]
cordl_type! {
    #[il2cpp("", "UIExtensionMethods", feature = "UIExtensionMethods")]
    class UIExtensionMethods: __il::Il2CppObject {
        methods {
            static fn CopySizeAndPositionFrom(target: __il::Gc<crate::UnityEngine::RectTransform>, source: __il::Gc<crate::UnityEngine::RectTransform>);
            static fn GetWorldRect(target: __il::Gc<crate::UnityEngine::RectTransform>) -> crate::UnityEngine::Rect;
        }
    }
}
