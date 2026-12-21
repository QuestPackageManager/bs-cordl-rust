use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceAllocator")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceAllocator", feature = "UnityEngine+Rendering+InstanceAllocator")]
    struct InstanceAllocator {
        fields {
            pub m_StructData: crate::Unity::Collections::NativeArray_1<i32>,
            pub m_FreeInstances: crate::Unity::Collections::NativeList_1<i32>,
            pub m_BaseInstanceOffset: i32,
            pub m_InstanceStride: i32,
        }
        methods {
            inst fn AllocateInstance() -> i32;
            inst fn Dispose();
            inst fn FreeInstance(instance: i32);
            inst fn GetNumAllocated() -> i32;
            inst fn Initialize(baseInstanceOffset: i32, instanceStride: i32);
            inst fn get_length() -> i32;
            inst fn get_valid() -> bool;
            inst fn set_length(value: i32);
        }
    }
}
