use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ScrollViewItemsVisibilityController")]
cordl_type! {
    #[il2cpp("HMUI", "ScrollViewItemsVisibilityController", feature = "HMUI+ScrollViewItemsVisibilityController")]
    class ScrollViewItemsVisibilityController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _viewport: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _contentRectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _items: __il::Gc<__il::Il2CppArray<__il::Gc<crate::HMUI::ScrollViewItemForVisibilityController>>>,
            pub _lastContentAnchoredPositionY: f32,
            pub _viewportWorldCorners: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub _upperItemsCornes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Tuple_2<__il::Gc<crate::HMUI::ScrollViewItemForVisibilityController>, f32>>>>,
            pub _lowerItemsCornes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Tuple_2<__il::Gc<crate::HMUI::ScrollViewItemForVisibilityController>, f32>>>>,
            pub _lowerLastVisibleIndex: i32,
            pub _upperLastVisibleIndex: i32,
            pub _contentMaxY: f32,
            pub _contentMinY: f32,
        }
        methods {
            inst fn CacheItemBounds();
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn UpdateVisibilityDownDirection(newContentAnchoredPositionY: f32);
            inst fn UpdateVisibilityUpDirection(newContentAnchoredPositionY: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
