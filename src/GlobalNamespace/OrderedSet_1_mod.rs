use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OrderedSet_1")]
cordl_type! {
    #[il2cpp("", "OrderedSet`1", feature = "OrderedSet_1")]
    class OrderedSet_1<T>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _comparison: __il::Gc<crate::System::Comparison_1<T>>,
            pub _processOrder: crate::GlobalNamespace::OrderedSet_1_ProcessOrder<T>,
            pub _sortIndices: __il::Gc<crate::System::Collections::Generic::Dictionary_2<T, __il::Gc<crate::GlobalNamespace::OrderedSet_1_Node<T>>>>,
            pub _head: __il::Gc<crate::GlobalNamespace::OrderedSet_1_Node<T>>,
            pub _tail: __il::Gc<crate::GlobalNamespace::OrderedSet_1_Node<T>>,
            pub _clearCount: i32,
        }
        types {
            #[cfg(feature = "OrderedSet_1+Node")]
            pub Node = crate::GlobalNamespace::OrderedSet_1_Node<T>;
            #[cfg(feature = "OrderedSet_1+ProcessOrder")]
            pub ProcessOrder = crate::GlobalNamespace::OrderedSet_1_ProcessOrder<T>;
        }
        methods {
            inst fn Add(item: T);
            inst fn AppendNode(node: __il::Gc<crate::GlobalNamespace::OrderedSet_1_Node<T>>);
            inst fn AppendNodeUnchecked(node: __il::Gc<crate::GlobalNamespace::OrderedSet_1_Node<T>>);
            inst fn Clear();
            inst fn Contains(item: T) -> bool;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>>;
            inst fn GetFirstOrDefault() -> T;
            ctor fn New(comparison: __il::Gc<crate::System::Comparison_1<T>>, processOrder: crate::GlobalNamespace::OrderedSet_1_ProcessOrder<T>);
            inst fn PrependNode(node: __il::Gc<crate::GlobalNamespace::OrderedSet_1_Node<T>>);
            inst fn PrependNodeUnchecked(node: __il::Gc<crate::GlobalNamespace::OrderedSet_1_Node<T>>);
            inst fn Remove(item: T) -> bool;
            inst fn RemoveNode(node: __il::Gc<crate::GlobalNamespace::OrderedSet_1_Node<T>>);
            inst fn SwapNodes(previous: __il::Gc<crate::GlobalNamespace::OrderedSet_1_Node<T>>, next: __il::Gc<crate::GlobalNamespace::OrderedSet_1_Node<T>>);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn TryGetFirst(value: __il::ByRefMut<T>) -> bool;
            inst fn UpdateSortedPosition_OrderedSet_1_Node1(node: __il::Gc<crate::GlobalNamespace::OrderedSet_1_Node<T>>) = "UpdateSortedPosition";
            inst fn UpdateSortedPosition_T0(item: T) = "UpdateSortedPosition";
            inst fn _ctor(comparison: __il::Gc<crate::System::Comparison_1<T>>, processOrder: crate::GlobalNamespace::OrderedSet_1_ProcessOrder<T>) = ".ctor";
            inst fn get_count() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_OrderedSet_1+Node")]
cordl_type! {
    #[il2cpp("", "OrderedSet`1/Node", feature = "OrderedSet_1+Node")]
    class OrderedSet_1_Node<T>: __il::Il2CppObject {
        fields {
            pub value: T,
            pub previous: __il::Gc<crate::GlobalNamespace::OrderedSet_1_Node<T>>,
            pub next: __il::Gc<crate::GlobalNamespace::OrderedSet_1_Node<T>>,
            pub isRemoved: bool,
            pub clearCount: i32,
        }
        methods {
            ctor fn New(value: T, clearCount: i32);
            inst fn _ctor(value: T, clearCount: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OrderedSet_1+ProcessOrder")]
cordl_type! {
    #[il2cpp("", "OrderedSet`1/ProcessOrder")]
    enum OrderedSet_1_ProcessOrder<T>: i32 {
        DontCare = 2i32,
        Fifo = 1i32,
        Lifo = 0i32,
    }
}
