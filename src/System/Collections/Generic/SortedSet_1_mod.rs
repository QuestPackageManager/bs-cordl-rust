use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+SortedSet_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "SortedSet`1", feature = "System+Collections+Generic+SortedSet_1")]
    class SortedSet_1<T>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<T>,
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<T>,
            crate::System::Collections::Generic::ISet_1<T>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Runtime::Serialization::IDeserializationCallback,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub root: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>,
            pub comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<T>>,
            pub count: i32,
            pub version: i32,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
            pub siInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>,
        }
        types {
            #[cfg(feature = "System+Collections+Generic+SortedSet_1+ElementCount")]
            pub ElementCount = crate::System::Collections::Generic::SortedSet_1_ElementCount<T>;
            #[cfg(feature = "System+Collections+Generic+SortedSet_1+Enumerator")]
            pub Enumerator = crate::System::Collections::Generic::SortedSet_1_Enumerator<T>;
            #[cfg(feature = "System+Collections+Generic+SortedSet_1+Node")]
            pub Node = crate::System::Collections::Generic::SortedSet_1_Node<T>;
            #[cfg(feature = "System+Collections+Generic+SortedSet_1+TreeSubSet")]
            pub TreeSubSet = crate::System::Collections::Generic::SortedSet_1_TreeSubSet<T>;
        }
        methods {
            inst fn Add(item: T) -> bool;
            inst fn AddAllElements(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            virtual(35) fn AddIfNotPresent(item: T) -> bool;
            virtual(32) fn BreadthFirstTreeWalk(action: __il::Gc<crate::System::Collections::Generic::TreeWalkPredicate_1<T>>) -> bool;
            inst fn CheckUniqueAndUnfoundElements(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, returnIfUnfound: bool) -> crate::System::Collections::Generic::SortedSet_1_ElementCount<T>;
            virtual(37) fn Clear();
            static fn ConstructRootFromSortedArray(arr: __il::Gc<__il::Il2CppArray<T>>, startIndex: i32, endIndex: i32, redNode: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>) -> __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>;
            virtual(38) fn Contains(item: T) -> bool;
            inst fn ContainsAllElements(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            inst fn CopyTo_Il2CppArray_i32_0(array: __il::Gc<__il::Il2CppArray<T>>, index: i32) = "CopyTo";
            inst fn CopyTo_i32_1(array: __il::Gc<__il::Il2CppArray<T>>, index: i32, count: i32) = "CopyTo";
            virtual(36) fn DoRemove(item: T) -> bool;
            inst fn ExceptWith(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            virtual(39) fn FindNode(item: T) -> __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>;
            inst fn FindRange(from: T, to: T, lowerBoundActive: bool, upperBoundActive: bool) -> __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>;
            inst fn GetEnumerator() -> crate::System::Collections::Generic::SortedSet_1_Enumerator<T>;
            virtual(46) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(45) fn GetViewBetween(lowerValue: T, upperValue: T) -> __il::Gc<crate::System::Collections::Generic::SortedSet_1<T>>;
            inst fn HasEqualComparer(other: __il::Gc<crate::System::Collections::Generic::SortedSet_1<T>>) -> bool;
            virtual(31) fn InOrderTreeWalk(action: __il::Gc<crate::System::Collections::Generic::TreeWalkPredicate_1<T>>) -> bool;
            inst fn InsertionBalance(current: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>, parent: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>>, grandParent: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>, greatGrandParent: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>);
            virtual(40) fn InternalIndexOf(item: T) -> i32;
            virtual(41) fn IntersectWith(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            virtual(42) fn IntersectWithEnumerable(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            inst fn IsProperSubsetOf(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            inst fn IsProperSupersetOf(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            inst fn IsSubsetOf(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            inst fn IsSubsetOfSortedSetWithSameComparer(asSorted: __il::Gc<crate::System::Collections::Generic::SortedSet_1<T>>) -> bool;
            inst fn IsSupersetOf(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            virtual(34) fn IsWithinRange(item: T) -> bool;
            static fn Log2(value: i32) -> i32;
            ctor fn New_0();
            ctor fn New_IComparer_1_1(comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<T>>);
            ctor fn New_IEnumerable_1_IComparer_1_2(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<T>>);
            ctor fn New_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(47) fn OnDeserialization(sender: __il::Gc<__il::Il2CppObject>);
            inst fn Overlaps(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            inst fn Remove(item: T) -> bool;
            inst fn RemoveAllElements(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            inst fn ReplaceChildOrRoot(parent: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>, child: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>, newChild: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>);
            inst fn ReplaceNode(_cordl_match: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>, parentOfMatch: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>, successor: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>, parentOfSuccessor: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>);
            inst fn SetEquals(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            inst fn SymmetricExceptWith(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            inst fn SymmetricExceptWithSameComparer_Il2CppArray_i32_1(other: __il::Gc<__il::Il2CppArray<T>>, count: i32) = "SymmetricExceptWithSameComparer";
            inst fn SymmetricExceptWithSameComparer_SortedSet_1_0(other: __il::Gc<crate::System::Collections::Generic::SortedSet_1<T>>) = "SymmetricExceptWithSameComparer";
            inst fn System_Collections_Generic_ICollection_T__Add(item: T) = "System.Collections.Generic.ICollection<T>.Add";
            inst fn System_Collections_Generic_ICollection_T__get_IsReadOnly() -> bool = "System.Collections.Generic.ICollection<T>.get_IsReadOnly";
            inst fn System_Collections_Generic_IEnumerable_T__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>> = "System.Collections.Generic.IEnumerable<T>.GetEnumerator";
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn System_Runtime_Serialization_IDeserializationCallback_OnDeserialization(sender: __il::Gc<__il::Il2CppObject>) = "System.Runtime.Serialization.IDeserializationCallback.OnDeserialization";
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn UnionWith(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            inst fn UpdateVersion();
            virtual(33) fn VersionCheck();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IComparer_1_1(comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<T>>) = ".ctor";
            inst fn _ctor_IEnumerable_1_IComparer_1_2(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<T>>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_Comparer() -> __il::Gc<crate::System::Collections::Generic::IComparer_1<T>>;
            inst fn get_Count() -> i32;
            inst fn get_Max() -> T;
            virtual(44) fn get_MaxInternal() -> T;
            inst fn get_Min() -> T;
            virtual(43) fn get_MinInternal() -> T;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+SortedSet_1+ElementCount")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "SortedSet`1/ElementCount", feature = "System+Collections+Generic+SortedSet_1+ElementCount")]
    struct SortedSet_1_ElementCount<T> {
        fields {
            pub UniqueCount: i32,
            pub UnfoundCount: i32,
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+SortedSet_1+Enumerator")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "SortedSet`1/Enumerator", feature = "System+Collections+Generic+SortedSet_1+Enumerator")]
    struct SortedSet_1_Enumerator<T> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<T>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
            crate::System::Runtime::Serialization::IDeserializationCallback,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _tree: __il::Gc<crate::System::Collections::Generic::SortedSet_1<T>>,
            pub _version: i32,
            pub _stack: __il::Gc<crate::System::Collections::Generic::Stack_1<__il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>>>,
            pub _current: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>,
            pub _reverse: bool,
        }
        methods {
            inst fn Dispose();
            inst fn Initialize();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn System_Runtime_Serialization_IDeserializationCallback_OnDeserialization(sender: __il::Gc<__il::Il2CppObject>) = "System.Runtime.Serialization.IDeserializationCallback.OnDeserialization";
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn _ctor_SortedSet_1_0(set: __il::Gc<crate::System::Collections::Generic::SortedSet_1<T>>) = ".ctor";
            inst fn _ctor__cordl_bool1(set: __il::Gc<crate::System::Collections::Generic::SortedSet_1<T>>, reverse: bool) = ".ctor";
            inst fn get_Current() -> T;
            inst fn get_NotStartedOrEnded() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+SortedSet_1+Node")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "SortedSet`1/Node", feature = "System+Collections+Generic+SortedSet_1+Node")]
    class SortedSet_1_Node<T>: __il::Il2CppObject {
        fields {
            pub _Item_k__BackingField: T,
            pub _Left_k__BackingField: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>,
            pub _Right_k__BackingField: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>,
            pub _Color_k__BackingField: crate::System::Collections::Generic::NodeColor,
        }
        methods {
            inst fn ColorBlack();
            inst fn ColorRed();
            inst fn DeepClone(count: i32) -> __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>;
            inst fn GetRotation(current: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>, sibling: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>) -> crate::System::Collections::Generic::TreeRotation;
            inst fn GetSibling(node: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>) -> __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>;
            static fn IsNonNullRed(node: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>) -> bool;
            static fn IsNullOrBlack(node: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>) -> bool;
            inst fn Merge2Nodes();
            ctor fn New(item: T, color: crate::System::Collections::Generic::NodeColor);
            inst fn ReplaceChild(child: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>, newChild: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>);
            inst fn Rotate(rotation: crate::System::Collections::Generic::TreeRotation) -> __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>;
            inst fn RotateLeft() -> __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>;
            inst fn RotateLeftRight() -> __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>;
            inst fn RotateRight() -> __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>;
            inst fn RotateRightLeft() -> __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>;
            inst fn ShallowClone() -> __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>;
            inst fn Split4Node();
            inst fn _ctor(item: T, color: crate::System::Collections::Generic::NodeColor) = ".ctor";
            inst fn get_Color() -> crate::System::Collections::Generic::NodeColor;
            inst fn get_Is2Node() -> bool;
            inst fn get_Is4Node() -> bool;
            inst fn get_IsBlack() -> bool;
            inst fn get_IsRed() -> bool;
            inst fn get_Item() -> T;
            inst fn get_Left() -> __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>;
            inst fn get_Right() -> __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>;
            inst fn set_Color(value: crate::System::Collections::Generic::NodeColor);
            inst fn set_Item(value: T);
            inst fn set_Left(value: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>);
            inst fn set_Right(value: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>);
        }
    }
}
