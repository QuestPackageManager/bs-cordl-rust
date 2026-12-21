use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+LinkedList_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "LinkedList`1", feature = "System+Collections+Generic+LinkedList_1")]
    class LinkedList_1<T>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<T>,
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<T>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Runtime::Serialization::IDeserializationCallback,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub head: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>,
            pub count: i32,
            pub version: i32,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
            pub _siInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>,
        }
        consts {
            CountName: &'static str = "Count";
            ValuesName: &'static str = "Data";
            VersionName: &'static str = "Version";
        }
        types {
            #[cfg(feature = "System+Collections+Generic+LinkedList_1+Enumerator")]
            pub Enumerator = crate::System::Collections::Generic::LinkedList_1_Enumerator<T>;
        }
        methods {
            inst fn AddAfter(node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>, newNode: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>);
            inst fn AddBefore_LinkedListNode_1_1(node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>, newNode: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>) = "AddBefore";
            inst fn AddBefore_T0(node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>, value: T) -> __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>> = "AddBefore";
            inst fn AddFirst_LinkedListNode_1_1(node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>) = "AddFirst";
            inst fn AddFirst_T0(value: T) -> __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>> = "AddFirst";
            inst fn AddLast_LinkedListNode_1_1(node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>) = "AddLast";
            inst fn AddLast_T0(value: T) -> __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>> = "AddLast";
            inst fn Clear();
            inst fn Contains(value: T) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<T>>, index: i32);
            inst fn Find(value: T) -> __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>;
            inst fn GetEnumerator() -> crate::System::Collections::Generic::LinkedList_1_Enumerator<T>;
            virtual(20) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn InternalInsertNodeBefore(node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>, newNode: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>);
            inst fn InternalInsertNodeToEmptyList(newNode: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>);
            inst fn InternalRemoveNode(node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>);
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(21) fn OnDeserialization(sender: __il::Gc<__il::Il2CppObject>);
            inst fn RemoveFirst();
            inst fn RemoveLast();
            inst fn Remove_LinkedListNode_1_1(node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>) = "Remove";
            inst fn Remove_T0(value: T) -> bool = "Remove";
            inst fn System_Collections_Generic_ICollection_T__Add(value: T) = "System.Collections.Generic.ICollection<T>.Add";
            inst fn System_Collections_Generic_ICollection_T__get_IsReadOnly() -> bool = "System.Collections.Generic.ICollection<T>.get_IsReadOnly";
            inst fn System_Collections_Generic_IEnumerable_T__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>> = "System.Collections.Generic.IEnumerable<T>.GetEnumerator";
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn ValidateNewNode(node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>);
            inst fn ValidateNode(node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_First() -> __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>;
            inst fn get_Last() -> __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+LinkedList_1+Enumerator")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "LinkedList`1/Enumerator", feature = "System+Collections+Generic+LinkedList_1+Enumerator")]
    struct LinkedList_1_Enumerator<T> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<T>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
            crate::System::Runtime::Serialization::IDeserializationCallback,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _list: __il::Gc<crate::System::Collections::Generic::LinkedList_1<T>>,
            pub _node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>,
            pub _version: i32,
            pub _current: T,
            pub _index: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn System_Runtime_Serialization_IDeserializationCallback_OnDeserialization(sender: __il::Gc<__il::Il2CppObject>) = "System.Runtime.Serialization.IDeserializationCallback.OnDeserialization";
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn _ctor_LinkedList_1_0(list: __il::Gc<crate::System::Collections::Generic::LinkedList_1<T>>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_Current() -> T;
        }
    }
}
