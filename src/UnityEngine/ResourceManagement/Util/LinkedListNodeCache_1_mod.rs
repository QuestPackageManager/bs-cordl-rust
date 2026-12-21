use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+LinkedListNodeCache_1")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "LinkedListNodeCache`1", feature = "UnityEngine+ResourceManagement+Util+LinkedListNodeCache_1")]
    class LinkedListNodeCache_1<T>: __il::Il2CppObject {
        fields {
            pub m_maxNodesAllowed: i32,
            pub m_NodesCreated: i32,
            pub m_NodeCache: __il::Gc<crate::System::Collections::Generic::Stack_1<__il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>>>,
        }
        methods {
            inst fn Acquire(val: T) -> __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>;
            inst fn InitCache(maxNodesAllowed: i32, initialCapacity: i32, initialPreallocateCount: i32);
            ctor fn New_0();
            ctor fn New_i32_i32_i32_1(maxNodesAllowed: i32, initialCapacity: i32, initialPreallocateCount: i32);
            inst fn Release(node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_i32_i32_1(maxNodesAllowed: i32, initialCapacity: i32, initialPreallocateCount: i32) = ".ctor";
            inst fn get_CachedNodeCount() -> i32;
            inst fn get_CreatedNodeCount() -> i32;
            inst fn set_CachedNodeCount(value: i32);
        }
    }
}
