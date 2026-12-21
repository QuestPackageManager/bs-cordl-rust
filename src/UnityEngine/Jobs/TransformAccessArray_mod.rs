use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Jobs+TransformAccessArray")]
cordl_type! {
    #[il2cpp("UnityEngine.Jobs", "TransformAccessArray", feature = "UnityEngine+Jobs+TransformAccessArray")]
    struct TransformAccessArray {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_TransformArray: crate::System::IntPtr,
        }
        methods {
            static fn Add_Injected(transformArrayIntPtr: crate::System::IntPtr, transform: crate::System::IntPtr);
            static fn Add_IntPtr_Transform1(transformArrayIntPtr: crate::System::IntPtr, transform: __il::Gc<crate::UnityEngine::Transform>) = "Add";
            inst fn Add_Transform0(transform: __il::Gc<crate::UnityEngine::Transform>) = "Add";
            static fn Allocate(capacity: i32, desiredJobCount: i32, array: __il::ByRefMut<crate::UnityEngine::Jobs::TransformAccessArray>);
            static fn Create(capacity: i32, desiredJobCount: i32) -> crate::System::IntPtr;
            static fn DestroyTransformAccessArray(transformArray: crate::System::IntPtr);
            inst fn Dispose();
            static fn GetLength(transformArrayIntPtr: crate::System::IntPtr) -> i32;
            static fn GetSortedToUserIndex(transformArrayIntPtr: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn GetSortedTransformAccess(transformArrayIntPtr: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn GetTransform(transformArrayIntPtr: crate::System::IntPtr, index: i32) -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn GetTransformAccessArrayForSchedule() -> crate::System::IntPtr;
            static fn GetTransform_Injected(transformArrayIntPtr: crate::System::IntPtr, index: i32) -> crate::System::IntPtr;
            static fn RemoveAtSwapBack_IntPtr_i32_1(transformArrayIntPtr: crate::System::IntPtr, index: i32) = "RemoveAtSwapBack";
            inst fn RemoveAtSwapBack_i32_0(index: i32) = "RemoveAtSwapBack";
            static fn SetCapacity(transformArrayIntPtr: crate::System::IntPtr, capacity: i32);
            inst fn _ctor(capacity: i32, desiredJobCount: i32) = ".ctor";
            inst fn get_Item(index: i32) -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_isCreated() -> bool;
            inst fn get_length() -> i32;
            inst fn set_capacity(value: i32);
        }
    }
}
