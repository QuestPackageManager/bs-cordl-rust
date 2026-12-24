use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+RBTree_1")]
cordl_type! {
    #[il2cpp("System.Data", "RBTree`1", feature = "System+Data+RBTree_1")]
    class RBTree_1<K>: __il::Il2CppObject, contract = RBTree_1_Methods {
        implements {
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _pageTable: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::RBTree_1_TreePage<K>>>>,
            pub _pageTableMap: __il::Gc<__il::Il2CppArray<i32>>,
            pub _inUsePageCount: i32,
            pub _nextFreePageLine: i32,
            pub root: i32,
            pub _version: i32,
            pub _inUseNodeCount: i32,
            pub _inUseSatelliteTreeCount: i32,
            pub _accessMethod: crate::System::Data::TreeAccessMethod,
        }
        types {
            #[cfg(feature = "System+Data+RBTree_1+Node")]
            pub Node = crate::System::Data::RBTree_1_Node<K>;
            #[cfg(feature = "System+Data+RBTree_1+NodeColor")]
            pub NodeColor = crate::System::Data::RBTree_1_NodeColor<K>;
            #[cfg(feature = "System+Data+RBTree_1+NodePath")]
            pub NodePath = crate::System::Data::RBTree_1_NodePath<K>;
            #[cfg(feature = "System+Data+RBTree_1+RBTreeEnumerator")]
            pub RBTreeEnumerator = crate::System::Data::RBTree_1_RBTreeEnumerator<K>;
            #[cfg(feature = "System+Data+RBTree_1+TreePage")]
            pub TreePage = crate::System::Data::RBTree_1_TreePage<K>;
        }
        methods {
            inst fn Add(item: K) -> i32;
            inst fn AllocPage(_cordl_size: i32) -> __il::Gc<crate::System::Data::RBTree_1_TreePage<K>>;
            inst fn Clear();
            abstract(5) fn CompareNode(record1: K, record2: K) -> i32;
            abstract(6) fn CompareSateliteTreeNode(record1: K, record2: K) -> i32;
            inst fn ComputeIndexByNode(nodeId: i32) -> i32;
            inst fn ComputeIndexWithSatelliteByNode(nodeId: i32) -> i32;
            inst fn ComputeNodeByIndex_ByRefMut0(index: i32, satelliteRootId: __il::ByRefMut<i32>) -> i32 = "ComputeNodeByIndex";
            inst fn ComputeNodeByIndex_i32_1(x_id: i32, index: i32) -> i32 = "ComputeNodeByIndex";
            inst fn CopyTo_Array0(array: __il::Gc<crate::System::Array>, index: i32) = "CopyTo";
            inst fn CopyTo_Il2CppArray1(array: __il::Gc<__il::Il2CppArray<K>>, index: i32) = "CopyTo";
            inst fn DecreaseSize(nodeId: i32);
            inst fn DeleteByIndex(i: i32) -> K;
            inst fn FreeNode(nodeId: i32);
            inst fn FreePage(page: __il::Gc<crate::System::Data::RBTree_1_TreePage<K>>);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn GetIndexByKey(key: K) -> i32;
            inst fn GetIndexByNode(node: i32) -> i32;
            inst fn GetIndexByNodePath(path: crate::System::Data::RBTree_1_NodePath<K>) -> i32;
            inst fn GetIndexOfPageWithFreeSlot(allocatedPage: bool) -> i32;
            static fn GetIntValueFromBitMap(bitMap: u32) -> i32;
            inst fn GetNewNode(key: K) -> i32;
            inst fn GetNodeByIndex(userIndex: i32) -> crate::System::Data::RBTree_1_NodePath<K>;
            inst fn GetNodeByKey(key: K) -> crate::System::Data::RBTree_1_NodePath<K>;
            inst fn IncreaseSize(nodeId: i32);
            inst fn IndexOf(nodeId: i32, item: K) -> i32;
            inst fn InitTree();
            inst fn InsertAt(position: i32, item: K, append: bool) -> i32;
            inst fn Insert_K0(item: K) -> i32 = "Insert";
            inst fn Insert_i32_K1(position: i32, item: K) -> i32 = "Insert";
            inst fn Key(nodeId: i32) -> K;
            inst fn Left(nodeId: i32) -> i32;
            inst fn LeftRotate(root_id: i32, x_id: i32, mainTreeNode: i32) -> i32;
            inst fn MarkPageFree(page: __il::Gc<crate::System::Data::RBTree_1_TreePage<K>>);
            inst fn MarkPageFull(page: __il::Gc<crate::System::Data::RBTree_1_TreePage<K>>);
            inst fn Minimum(x_id: i32) -> i32;
            ctor fn New(accessMethod: crate::System::Data::TreeAccessMethod);
            inst fn Next(nodeId: i32) -> i32;
            inst fn Parent(nodeId: i32) -> i32;
            inst fn RBDelete(z_id: i32) -> i32;
            inst fn RBDeleteFixup(root_id: i32, x_id: i32, px_id: i32, mainTreeNodeID: i32) -> i32;
            inst fn RBDeleteX(root_id: i32, z_id: i32, mainTreeNodeID: i32) -> i32;
            inst fn RBInsert(root_id: i32, x_id: i32, mainTreeNodeID: i32, position: i32, append: bool) -> i32;
            inst fn RecomputeSize(nodeId: i32);
            inst fn RemoveAt(position: i32);
            inst fn Right(nodeId: i32) -> i32;
            inst fn RightRotate(root_id: i32, x_id: i32, mainTreeNode: i32) -> i32;
            inst fn SearchSubTree(root_id: i32, key: K) -> i32;
            inst fn SetColor(nodeId: i32, color: crate::System::Data::RBTree_1_NodeColor<K>);
            inst fn SetKey(nodeId: i32, key: K);
            inst fn SetLeft(nodeId: i32, leftNodeId: i32);
            inst fn SetNext(nodeId: i32, nextNodeId: i32);
            inst fn SetParent(nodeId: i32, parentNodeId: i32);
            inst fn SetRight(nodeId: i32, rightNodeId: i32);
            inst fn SetSubTreeSize(nodeId: i32, _cordl_size: i32);
            inst fn SubTreeSize(nodeId: i32) -> i32;
            inst fn Successor_ByRefMut_ByRefMut1(nodeId: __il::ByRefMut<i32>, mainTreeNodeId: __il::ByRefMut<i32>) -> bool = "Successor";
            inst fn Successor_i32_0(x_id: i32) -> i32 = "Successor";
            inst fn UpdateNodeKey(currentKey: K, newKey: K);
            inst fn _ctor(accessMethod: crate::System::Data::TreeAccessMethod) = ".ctor";
            inst fn color(nodeId: i32) -> crate::System::Data::RBTree_1_NodeColor<K>;
            inst fn get_Count() -> i32;
            inst fn get_HasDuplicates() -> bool;
            inst fn get_Item(index: i32) -> K;
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+RBTree_1+Node")]
cordl_type! {
    #[il2cpp("System.Data", "RBTree`1/Node", feature = "System+Data+RBTree_1+Node")]
    struct RBTree_1_Node<K> {
        fields {
            pub _selfId: i32,
            pub _leftId: i32,
            pub _rightId: i32,
            pub _parentId: i32,
            pub _nextId: i32,
            pub _subTreeSize: i32,
            pub _keyOfNode: K,
            pub _nodeColor: crate::System::Data::RBTree_1_NodeColor<K>,
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+RBTree_1+NodeColor")]
cordl_type! {
    #[il2cpp("System.Data", "RBTree`1/NodeColor")]
    enum RBTree_1_NodeColor<K>: i32 {
        black = 1i32,
        red = 0i32,
    }
}
#[cfg(feature = "cordl_class_System+Data+RBTree_1+NodePath")]
cordl_type! {
    #[il2cpp("System.Data", "RBTree`1/NodePath", feature = "System+Data+RBTree_1+NodePath")]
    struct RBTree_1_NodePath<K> {
        fields {
            pub _nodeID: i32,
            pub _mainTreeNodeID: i32,
        }
        methods {
            inst fn _ctor(nodeID: i32, mainTreeNodeID: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+RBTree_1+RBTreeEnumerator")]
cordl_type! {
    #[il2cpp("System.Data", "RBTree`1/RBTreeEnumerator", feature = "System+Data+RBTree_1+RBTreeEnumerator")]
    struct RBTree_1_RBTreeEnumerator<K> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<K>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _tree: __il::Gc<crate::System::Data::RBTree_1<K>>,
            pub _version: i32,
            pub _index: i32,
            pub _mainTreeNodeId: i32,
            pub _current: K,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor_RBTree_1_0(tree: __il::Gc<crate::System::Data::RBTree_1<K>>) = ".ctor";
            inst fn _ctor_i32_1(tree: __il::Gc<crate::System::Data::RBTree_1<K>>, position: i32) = ".ctor";
            inst fn get_Current() -> K;
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+RBTree_1+TreePage")]
cordl_type! {
    #[il2cpp("System.Data", "RBTree`1/TreePage", feature = "System+Data+RBTree_1+TreePage")]
    class RBTree_1_TreePage<K>: __il::Il2CppObject {
        fields {
            pub _slots: __il::Gc<__il::Il2CppArray<crate::System::Data::RBTree_1_Node<K>>>,
            pub _slotMap: __il::Gc<__il::Il2CppArray<i32>>,
            pub _inUseCount: i32,
            pub _pageId: i32,
            pub _nextFreeSlotLine: i32,
        }
        methods {
            inst fn AllocSlot(tree: __il::Gc<crate::System::Data::RBTree_1<K>>) -> i32;
            ctor fn New(_cordl_size: i32);
            inst fn _ctor(_cordl_size: i32) = ".ctor";
            inst fn get_InUseCount() -> i32;
            inst fn get_PageId() -> i32;
            inst fn set_InUseCount(value: i32);
            inst fn set_PageId(value: i32);
        }
    }
}
