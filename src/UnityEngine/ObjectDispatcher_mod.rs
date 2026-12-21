use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ObjectDispatcher")]
cordl_type! {
    #[il2cpp("UnityEngine", "ObjectDispatcher", feature = "UnityEngine+ObjectDispatcher")]
    class ObjectDispatcher: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub m_DispatchAllocator: crate::Unity::Collections::Allocator,
            pub m_TypeDispatchData: crate::UnityEngine::TypeDispatchData,
            pub m_TransformDispatchData: crate::UnityEngine::TransformDispatchData,
            pub m_TransformedComponents: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Component>>>,
            pub m_TypeDataCallback: __il::Gc<crate::System::Action_1<crate::UnityEngine::TypeDispatchData>>,
            pub m_TransformDataCallback: __il::Gc<crate::System::Action_1<crate::UnityEngine::TransformDispatchData>>,
            pub m_TransformComponentCallback: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Component>>>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+ObjectDispatcher+TransformTrackingType")]
            pub TransformTrackingType = crate::UnityEngine::ObjectDispatcher_TransformTrackingType;
            #[cfg(feature = "UnityEngine+ObjectDispatcher+TypeTrackingFlags")]
            pub TypeTrackingFlags = crate::UnityEngine::ObjectDispatcher_TypeTrackingFlags;
        }
        methods {
            static fn CreateDispatchSystemHandle() -> crate::System::IntPtr;
            static fn DestroyDispatchSystemHandle(ptr: crate::System::IntPtr);
            inst fn DispatchCallback_Il2CppArray2(components: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Component>>>) = "DispatchCallback";
            inst fn DispatchCallback_TransformDispatchData1(data: crate::UnityEngine::TransformDispatchData) = "DispatchCallback";
            inst fn DispatchCallback_TypeDispatchData0(data: crate::UnityEngine::TypeDispatchData) = "DispatchCallback";
            inst fn DispatchTransformChangesAndClear(_cordl_type: __il::Gc<crate::System::Type>, trackingType: crate::UnityEngine::ObjectDispatcher_TransformTrackingType, callback: __il::Gc<crate::System::Action_1<crate::UnityEngine::TransformDispatchData>>);
            static fn DispatchTransformDataChangesAndClear(ptr: crate::System::IntPtr, _cordl_type: __il::Gc<crate::System::Type>, trackingType: crate::UnityEngine::ObjectDispatcher_TransformTrackingType, callback: __il::Gc<crate::System::Action_8<crate::System::IntPtr, crate::System::IntPtr, crate::System::IntPtr, crate::System::IntPtr, crate::System::IntPtr, crate::System::IntPtr, i32, __il::Gc<crate::System::Action_1<crate::UnityEngine::TransformDispatchData>>>>, param: __il::Gc<crate::System::Action_1<crate::UnityEngine::TransformDispatchData>>);
            static fn DispatchTypeChangesAndClear_IntPtr_Type_Action_6__cordl_bool_Action_1_1(ptr: crate::System::IntPtr, _cordl_type: __il::Gc<crate::System::Type>, callback: __il::Gc<crate::System::Action_6<__il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>, crate::System::IntPtr, crate::System::IntPtr, i32, i32, __il::Gc<crate::System::Action_1<crate::UnityEngine::TypeDispatchData>>>>, sortByInstanceID: bool, noScriptingArray: bool, param: __il::Gc<crate::System::Action_1<crate::UnityEngine::TypeDispatchData>>) = "DispatchTypeChangesAndClear";
            inst fn DispatchTypeChangesAndClear_Type_Action_1__cordl_bool0(_cordl_type: __il::Gc<crate::System::Type>, callback: __il::Gc<crate::System::Action_1<crate::UnityEngine::TypeDispatchData>>, sortByInstanceID: bool, noScriptingArray: bool) = "DispatchTypeChangesAndClear";
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            static fn EnableTransformTracking_IntPtr_Type_ObjectDispatcher_TransformTrackingType2(ptr: crate::System::IntPtr, _cordl_type: __il::Gc<crate::System::Type>, trackingType: crate::UnityEngine::ObjectDispatcher_TransformTrackingType) = "EnableTransformTracking";
            inst fn EnableTransformTracking_ObjectDispatcher_TransformTrackingType1<T>(trackingType: crate::UnityEngine::ObjectDispatcher_TransformTrackingType) = "EnableTransformTracking";
            inst fn EnableTransformTracking_ObjectDispatcher_TransformTrackingType_Il2CppArray0(trackingType: crate::UnityEngine::ObjectDispatcher_TransformTrackingType, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) = "EnableTransformTracking";
            static fn EnableTypeTracking_IntPtr_Type_ObjectDispatcher_TypeTrackingFlags2(ptr: crate::System::IntPtr, _cordl_type: __il::Gc<crate::System::Type>, typeTrackingMask: crate::UnityEngine::ObjectDispatcher_TypeTrackingFlags) = "EnableTypeTracking";
            inst fn EnableTypeTracking_ObjectDispatcher_TypeTrackingFlags1<T>(typeTrackingMask: crate::UnityEngine::ObjectDispatcher_TypeTrackingFlags) = "EnableTypeTracking";
            inst fn EnableTypeTracking_ObjectDispatcher_TypeTrackingFlags_Il2CppArray0(typeTrackingMask: crate::UnityEngine::ObjectDispatcher_TypeTrackingFlags, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) = "EnableTypeTracking";
            virtual(1) fn Finalize();
            inst fn GetTransformChangesAndClear_ObjectDispatcher_TransformTrackingType_Allocator1<T>(trackingType: crate::UnityEngine::ObjectDispatcher_TransformTrackingType, allocator: crate::Unity::Collections::Allocator) -> crate::UnityEngine::TransformDispatchData = "GetTransformChangesAndClear";
            inst fn GetTransformChangesAndClear_Type_ObjectDispatcher_TransformTrackingType_Allocator0(_cordl_type: __il::Gc<crate::System::Type>, trackingType: crate::UnityEngine::ObjectDispatcher_TransformTrackingType, allocator: crate::Unity::Collections::Allocator) -> crate::UnityEngine::TransformDispatchData = "GetTransformChangesAndClear";
            inst fn GetTypeChangesAndClear_Allocator__cordl_bool1<T>(allocator: crate::Unity::Collections::Allocator, sortByInstanceID: bool, noScriptingArray: bool) -> crate::UnityEngine::TypeDispatchData = "GetTypeChangesAndClear";
            inst fn GetTypeChangesAndClear_Type_Allocator__cordl_bool0(_cordl_type: __il::Gc<crate::System::Type>, allocator: crate::Unity::Collections::Allocator, sortByInstanceID: bool, noScriptingArray: bool) -> crate::UnityEngine::TypeDispatchData = "GetTypeChangesAndClear";
            ctor fn New();
            inst fn ValidateComponentTypeAndThrow(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn ValidateSystemHandleAndThrow();
            inst fn ValidateTypeAndThrow(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor() = ".ctor";
            inst fn get_valid() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ObjectDispatcher+TransformTrackingType")]
cordl_type! {
    #[il2cpp("UnityEngine", "ObjectDispatcher/TransformTrackingType")]
    enum ObjectDispatcher_TransformTrackingType: i32 {
        GlobalTRS = 0i32,
        Hierarchy = 2i32,
        LocalTRS = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ObjectDispatcher+TypeTrackingFlags")]
cordl_type! {
    #[il2cpp("UnityEngine", "ObjectDispatcher/TypeTrackingFlags")]
    enum ObjectDispatcher_TypeTrackingFlags: i32 {
        All = 7i32,
        Assets = 2i32,
        Default = 3i32,
        EditorOnlyObjects = 4i32,
        SceneObjects = 1i32,
    }
}
