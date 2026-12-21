use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+LRUCache_2")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "LRUCache`2", feature = "UnityEngine+ResourceManagement+Util+LRUCache_2")]
    struct LRUCache_2<TKey, TValue> {
        fields {
            pub requestHits: i32,
            pub requestCount: i32,
            pub entryLimit: i32,
            pub cache: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, crate::UnityEngine::ResourceManagement::Util::LRUCache_2_Entry<TKey, TValue>>>,
            pub lru: __il::Gc<crate::System::Collections::Generic::LinkedList_1<TKey>>,
            pub nodeCache: __il::Gc<crate::UnityEngine::ResourceManagement::Util::LinkedListNodeCache_1<TKey>>,
        }
        types {
            #[cfg(feature = "UnityEngine+ResourceManagement+Util+LRUCache_2+Entry")]
            pub Entry = crate::UnityEngine::ResourceManagement::Util::LRUCache_2_Entry<TKey, TValue>;
        }
        methods {
            inst fn TryAdd(id: TKey, obj: TValue) -> bool;
            inst fn TryGet(offset: TKey, val: __il::ByRefMut<TValue>) -> bool;
            inst fn _ctor(limit: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+LRUCache_2+Entry")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "LRUCache`2/Entry", feature = "UnityEngine+ResourceManagement+Util+LRUCache_2+Entry")]
    struct LRUCache_2_Entry<TKey, TValue> {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::ResourceManagement::Util::LRUCache_2_Entry<TKey, TValue>>,
        }
        fields {
            pub lruNode: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<TKey>>,
            pub Value: TValue,
        }
        methods {
            inst fn Equals(other: crate::UnityEngine::ResourceManagement::Util::LRUCache_2_Entry<TKey, TValue>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
        }
    }
}
