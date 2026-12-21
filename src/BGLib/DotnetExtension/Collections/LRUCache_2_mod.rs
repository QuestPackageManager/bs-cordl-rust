use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+DotnetExtension+Collections+LRUCache_2")]
cordl_type! {
    #[il2cpp("BGLib.DotnetExtension.Collections", "LRUCache`2", feature = "BGLib+DotnetExtension+Collections+LRUCache_2")]
    class LRUCache_2<TKey, TValue>: __il::Il2CppObject {
        fields {
            pub itemWillBeRemovedFromCacheEvent: __il::Gc<crate::System::Action_2<TKey, TValue>>,
            pub _cacheContent: __il::Gc<crate::System::Collections::Generic::LinkedList_1<__il::Gc<crate::BGLib::DotnetExtension::Collections::LRUCache_2_CacheElement<TKey, TValue>>>>,
            pub _index: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::BGLib::DotnetExtension::Collections::LRUCache_2_CacheElement<TKey, TValue>>>>>>,
            pub _maxNumberElements: i32,
        }
        types {
            #[cfg(feature = "BGLib+DotnetExtension+Collections+LRUCache_2+CacheElement")]
            pub CacheElement = crate::BGLib::DotnetExtension::Collections::LRUCache_2_CacheElement<TKey, TValue>;
        }
        methods {
            inst fn Add(key: TKey, value: TValue);
            inst fn Clear();
            inst fn IsInCache(key: TKey) -> bool;
            inst fn MakeNodeMostRecentlyUsed(node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::BGLib::DotnetExtension::Collections::LRUCache_2_CacheElement<TKey, TValue>>>>);
            ctor fn New(maxNumberElements: i32);
            inst fn RemoveLeastUsedElement();
            inst fn TryGetFromCache(key: TKey, value: __il::ByRefMut<TValue>) -> bool;
            inst fn _ctor(maxNumberElements: i32) = ".ctor";
            inst fn add_itemWillBeRemovedFromCacheEvent(value: __il::Gc<crate::System::Action_2<TKey, TValue>>);
            inst fn get_Count() -> i32;
            inst fn remove_itemWillBeRemovedFromCacheEvent(value: __il::Gc<crate::System::Action_2<TKey, TValue>>);
        }
    }
}
#[cfg(feature = "cordl_class_BGLib+DotnetExtension+Collections+LRUCache_2+CacheElement")]
cordl_type! {
    #[il2cpp("BGLib.DotnetExtension.Collections", "LRUCache`2/CacheElement", feature = "BGLib+DotnetExtension+Collections+LRUCache_2+CacheElement")]
    class LRUCache_2_CacheElement<TKey, TValue>: __il::Il2CppObject {
        fields {
            pub _key: TKey,
            pub value: TValue,
        }
        methods {
            ctor fn New(key: TKey, value: TValue);
            inst fn _ctor(key: TKey, value: TValue) = ".ctor";
            inst fn get_key() -> TKey;
        }
    }
}
