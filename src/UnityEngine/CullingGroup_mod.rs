use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CullingGroup")]
cordl_type! {
    #[il2cpp("UnityEngine", "CullingGroup", feature = "UnityEngine+CullingGroup")]
    class CullingGroup: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub m_OnStateChanged: __il::Gc<crate::UnityEngine::CullingGroup_StateChanged>,
        }
        types {
            #[cfg(feature = "UnityEngine+CullingGroup+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::CullingGroup_BindingsMarshaller;
            #[cfg(feature = "UnityEngine+CullingGroup+StateChanged")]
            pub StateChanged = crate::UnityEngine::CullingGroup_StateChanged;
        }
        methods {
            inst fn Dispose();
            inst fn DisposeInternal();
            static fn DisposeInternal_Injected(_unity_self: crate::System::IntPtr);
            virtual(1) fn Finalize();
            inst fn FinalizerFailure();
            static fn FinalizerFailure_Injected(_unity_self: crate::System::IntPtr);
            static fn Init(scripting: __il::Gc<__il::Il2CppObject>) -> crate::System::IntPtr;
            ctor fn New();
            inst fn QueryIndices_Il2CppArray_i32_0(visible: bool, result: __il::Gc<__il::Il2CppArray<i32>>, firstIndex: i32) -> i32 = "QueryIndices";
            static fn QueryIndices_Injected(_unity_self: crate::System::IntPtr, visible: bool, distanceIndex: i32, options: crate::UnityEngine::CullingQueryOptions, result: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, firstIndex: i32) -> i32;
            inst fn QueryIndices_i32_CullingQueryOptions_Il2CppArray_i32_1(visible: bool, distanceIndex: i32, options: crate::UnityEngine::CullingQueryOptions, result: __il::Gc<__il::Il2CppArray<i32>>, firstIndex: i32) -> i32 = "QueryIndices";
            static fn SendEvents(cullingGroup: __il::Gc<crate::UnityEngine::CullingGroup>, eventsPtr: crate::System::IntPtr, count: i32);
            inst fn SetBoundingDistances(distances: __il::Gc<__il::Il2CppArray<f32>>);
            static fn SetBoundingDistances_Injected(_unity_self: crate::System::IntPtr, distances: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn SetBoundingSphereCount(count: i32);
            static fn SetBoundingSphereCount_Injected(_unity_self: crate::System::IntPtr, count: i32);
            inst fn SetBoundingSpheres(array: __il::Gc<__il::Il2CppArray<crate::UnityEngine::BoundingSphere>>);
            static fn SetBoundingSpheres_Injected(_unity_self: crate::System::IntPtr, array: __il::Gc<__il::Il2CppArray<crate::UnityEngine::BoundingSphere>>);
            inst fn SetDistanceReferencePoint(point: crate::UnityEngine::Vector3);
            inst fn SetDistanceReferencePoint_InternalVector3(point: crate::UnityEngine::Vector3);
            static fn SetDistanceReferencePoint_InternalVector3_Injected(_unity_self: crate::System::IntPtr, point: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn _ctor() = ".ctor";
            inst fn set_targetCamera(value: __il::Gc<crate::UnityEngine::Camera>);
            static fn set_targetCamera_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+CullingGroup+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine", "CullingGroup/BindingsMarshaller", feature = "UnityEngine+CullingGroup+BindingsMarshaller")]
    class CullingGroup_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(cullingGroup: __il::Gc<crate::UnityEngine::CullingGroup>) -> crate::System::IntPtr;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+CullingGroup+StateChanged")]
cordl_type! {
    #[il2cpp("UnityEngine", "CullingGroup/StateChanged", feature = "UnityEngine+CullingGroup+StateChanged")]
    class CullingGroup_StateChanged: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(sphere: crate::UnityEngine::CullingGroupEvent);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
