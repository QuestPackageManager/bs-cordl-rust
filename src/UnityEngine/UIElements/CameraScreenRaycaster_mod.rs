use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+CameraScreenRaycaster")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "CameraScreenRaycaster", feature = "UnityEngine+UIElements+CameraScreenRaycaster")]
    class CameraScreenRaycaster: __il::Il2CppObject {
        implements {
            crate::UnityEngine::UIElements::IScreenRaycaster,
        }
        fields {
            pub cameras: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Camera>>>,
            pub singleCamera: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Camera>>>,
            pub layerMask: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+CameraScreenRaycaster+CameraRayEnumerator")]
            pub CameraRayEnumerator = crate::UnityEngine::UIElements::CameraScreenRaycaster_CameraRayEnumerator;
        }
        methods {
            static fn IsValid(camera: __il::Gc<crate::UnityEngine::Camera>, layerMask: i32, targetDisplay: crate::System::Nullable_1<i32>) -> bool;
            static fn MakeRay_Camera_Vector2_ByRefMut1(camera: __il::Gc<crate::UnityEngine::Camera>, mousePosition: crate::UnityEngine::Vector2, ray: __il::ByRefMut<crate::UnityEngine::Ray>) -> bool = "MakeRay";
            inst fn MakeRay_Vector2_i32_Nullable_1_0(mousePosition: crate::UnityEngine::Vector2, pointerId: i32, targetDisplay: crate::System::Nullable_1<i32>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::ValueTuple_3<crate::UnityEngine::Ray, __il::Gc<crate::UnityEngine::Camera>, bool>>> = "MakeRay";
            ctor fn New();
            virtual(6) fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+CameraScreenRaycaster+CameraRayEnumerator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "CameraScreenRaycaster/CameraRayEnumerator", feature = "UnityEngine+UIElements+CameraScreenRaycaster+CameraRayEnumerator")]
    class CameraScreenRaycaster_CameraRayEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::System::ValueTuple_3<crate::UnityEngine::Ray, __il::Gc<crate::UnityEngine::Camera>, bool>>,
            crate::System::Collections::Generic::IEnumerator_1<crate::System::ValueTuple_3<crate::UnityEngine::Ray, __il::Gc<crate::UnityEngine::Camera>, bool>>,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Cameras: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Camera>>>,
            pub m_LayerMask: i32,
            pub m_MousePosition: crate::UnityEngine::Vector2,
            pub m_TargetDisplay: crate::System::Nullable_1<i32>,
            pub m_Index: i32,
            pub m_CurrentCamera: __il::Gc<crate::UnityEngine::Camera>,
            pub m_CurrentRay: crate::UnityEngine::Ray,
            pub m_IsInsideCameraRect: bool,
        }
        methods {
            inst fn Dispose();
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::ValueTuple_3<crate::UnityEngine::Ray, __il::Gc<crate::UnityEngine::Camera>, bool>>>;
            static fn GetPooled(cameras: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Camera>>>, layerMask: i32, mousePosition: crate::UnityEngine::Vector2, targetDisplay: crate::System::Nullable_1<i32>) -> __il::Gc<crate::UnityEngine::UIElements::CameraScreenRaycaster_CameraRayEnumerator>;
            inst fn MoveNext() -> bool;
            ctor fn New();
            inst fn Reset();
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor() = ".ctor";
            inst fn get_Current() -> crate::System::ValueTuple_3<crate::UnityEngine::Ray, __il::Gc<crate::UnityEngine::Camera>, bool>;
        }
    }
}
