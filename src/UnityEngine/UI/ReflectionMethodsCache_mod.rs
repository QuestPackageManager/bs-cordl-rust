use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+ReflectionMethodsCache")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "ReflectionMethodsCache", feature = "UnityEngine+UI+ReflectionMethodsCache")]
    class ReflectionMethodsCache: __il::Il2CppObject {
        fields {
            pub raycast3D: __il::Gc<crate::UnityEngine::UI::ReflectionMethodsCache_Raycast3DCallback>,
            pub raycast3DAll: __il::Gc<crate::UnityEngine::UI::ReflectionMethodsCache_RaycastAllCallback>,
            pub getRaycastNonAlloc: __il::Gc<crate::UnityEngine::UI::ReflectionMethodsCache_GetRaycastNonAllocCallback>,
            pub raycast2D: __il::Gc<crate::UnityEngine::UI::ReflectionMethodsCache_Raycast2DCallback>,
            pub getRayIntersectionAll: __il::Gc<crate::UnityEngine::UI::ReflectionMethodsCache_GetRayIntersectionAllCallback>,
            pub getRayIntersectionAllNonAlloc: __il::Gc<crate::UnityEngine::UI::ReflectionMethodsCache_GetRayIntersectionAllNonAllocCallback>,
        }
        types {
            #[cfg(feature = "UnityEngine+UI+ReflectionMethodsCache+GetRayIntersectionAllCallback")]
            pub GetRayIntersectionAllCallback = crate::UnityEngine::UI::ReflectionMethodsCache_GetRayIntersectionAllCallback;
            #[cfg(feature = "UnityEngine+UI+ReflectionMethodsCache+GetRayIntersectionAllNonAllocCallback")]
            pub GetRayIntersectionAllNonAllocCallback = crate::UnityEngine::UI::ReflectionMethodsCache_GetRayIntersectionAllNonAllocCallback;
            #[cfg(feature = "UnityEngine+UI+ReflectionMethodsCache+GetRaycastNonAllocCallback")]
            pub GetRaycastNonAllocCallback = crate::UnityEngine::UI::ReflectionMethodsCache_GetRaycastNonAllocCallback;
            #[cfg(feature = "UnityEngine+UI+ReflectionMethodsCache+Raycast2DCallback")]
            pub Raycast2DCallback = crate::UnityEngine::UI::ReflectionMethodsCache_Raycast2DCallback;
            #[cfg(feature = "UnityEngine+UI+ReflectionMethodsCache+Raycast3DCallback")]
            pub Raycast3DCallback = crate::UnityEngine::UI::ReflectionMethodsCache_Raycast3DCallback;
            #[cfg(feature = "UnityEngine+UI+ReflectionMethodsCache+RaycastAllCallback")]
            pub RaycastAllCallback = crate::UnityEngine::UI::ReflectionMethodsCache_RaycastAllCallback;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_Singleton() -> __il::Gc<crate::UnityEngine::UI::ReflectionMethodsCache>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+ReflectionMethodsCache+GetRayIntersectionAllCallback")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "ReflectionMethodsCache/GetRayIntersectionAllCallback", feature = "UnityEngine+UI+ReflectionMethodsCache+GetRayIntersectionAllCallback")]
    class ReflectionMethodsCache_GetRayIntersectionAllCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(r: crate::UnityEngine::Ray, f: f32, i: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit2D>>;
            virtual(13) fn Invoke(r: crate::UnityEngine::Ray, f: f32, i: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit2D>>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UI+ReflectionMethodsCache+GetRayIntersectionAllNonAllocCallback"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "ReflectionMethodsCache/GetRayIntersectionAllNonAllocCallback", feature = "UnityEngine+UI+ReflectionMethodsCache+GetRayIntersectionAllNonAllocCallback")]
    class ReflectionMethodsCache_GetRayIntersectionAllNonAllocCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(r: crate::UnityEngine::Ray, results: __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit2D>>, f: f32, i: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(13) fn Invoke(r: crate::UnityEngine::Ray, results: __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit2D>>, f: f32, i: i32) -> i32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+ReflectionMethodsCache+GetRaycastNonAllocCallback")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "ReflectionMethodsCache/GetRaycastNonAllocCallback", feature = "UnityEngine+UI+ReflectionMethodsCache+GetRaycastNonAllocCallback")]
    class ReflectionMethodsCache_GetRaycastNonAllocCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(r: crate::UnityEngine::Ray, results: __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit>>, f: f32, i: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(13) fn Invoke(r: crate::UnityEngine::Ray, results: __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit>>, f: f32, i: i32) -> i32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+ReflectionMethodsCache+Raycast2DCallback")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "ReflectionMethodsCache/Raycast2DCallback", feature = "UnityEngine+UI+ReflectionMethodsCache+Raycast2DCallback")]
    class ReflectionMethodsCache_Raycast2DCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(p1: crate::UnityEngine::Vector2, p2: crate::UnityEngine::Vector2, f: f32, i: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::UnityEngine::RaycastHit2D;
            virtual(13) fn Invoke(p1: crate::UnityEngine::Vector2, p2: crate::UnityEngine::Vector2, f: f32, i: i32) -> crate::UnityEngine::RaycastHit2D;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+ReflectionMethodsCache+Raycast3DCallback")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "ReflectionMethodsCache/Raycast3DCallback", feature = "UnityEngine+UI+ReflectionMethodsCache+Raycast3DCallback")]
    class ReflectionMethodsCache_Raycast3DCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(r: crate::UnityEngine::Ray, hit: __il::ByRefMut<crate::UnityEngine::RaycastHit>, f: f32, i: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(hit: __il::ByRefMut<crate::UnityEngine::RaycastHit>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(r: crate::UnityEngine::Ray, hit: __il::ByRefMut<crate::UnityEngine::RaycastHit>, f: f32, i: i32) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+ReflectionMethodsCache+RaycastAllCallback")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "ReflectionMethodsCache/RaycastAllCallback", feature = "UnityEngine+UI+ReflectionMethodsCache+RaycastAllCallback")]
    class ReflectionMethodsCache_RaycastAllCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(r: crate::UnityEngine::Ray, f: f32, i: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit>>;
            virtual(13) fn Invoke(r: crate::UnityEngine::Ray, f: f32, i: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit>>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
