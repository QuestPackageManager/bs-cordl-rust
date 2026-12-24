use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IScreenRaycaster")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IScreenRaycaster", feature = "UnityEngine+UIElements+IScreenRaycaster")]
    interface IScreenRaycaster, contract = IScreenRaycaster_Methods {
        methods {
            virtual(1) fn MakeRay(mousePosition: crate::UnityEngine::Vector2, pointerId: i32, targetDisplay: crate::System::Nullable_1<i32>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::ValueTuple_3<crate::UnityEngine::Ray, __il::Gc<crate::UnityEngine::Camera>, bool>>>;
            virtual(0) fn Update();
        }
    }
}
