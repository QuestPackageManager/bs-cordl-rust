use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+HashSet_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "HashSet`1", feature = "System+Collections+Generic+HashSet_1")]
    class HashSet_1<T>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<T>,
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<T>,
            crate::System::Collections::Generic::ISet_1<T>,
            crate::System::Collections::IEnumerable,
            crate::System::Runtime::Serialization::IDeserializationCallback,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _buckets: __il::Gc<__il::Il2CppArray<i32>>,
            pub _slots: __il::Gc<__il::Il2CppArray<crate::System::Collections::Generic::HashSet_1_Slot<T>>>,
            pub _count: i32,
            pub _lastIndex: i32,
            pub _freeList: i32,
            pub _comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<T>>,
            pub _version: i32,
            pub _siInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>,
        }
        consts {
            CapacityName: &'static str = "Capacity";
            ComparerName: &'static str = "Comparer";
            ElementsName: &'static str = "Elements";
            Lower31BitMask: i32 = 2147483647i32;
            ShrinkThreshold: i32 = 3i32;
            StackAllocThreshold: i32 = 100i32;
            VersionName: &'static str = "Version";
        }
        types {
            #[cfg(feature = "System+Collections+Generic+HashSet_1+ElementCount")]
            pub ElementCount = crate::System::Collections::Generic::HashSet_1_ElementCount<T>;
            #[cfg(feature = "System+Collections+Generic+HashSet_1+Enumerator")]
            pub Enumerator = crate::System::Collections::Generic::HashSet_1_Enumerator<T>;
            #[cfg(feature = "System+Collections+Generic+HashSet_1+Slot")]
            pub Slot = crate::System::Collections::Generic::HashSet_1_Slot<T>;
        }
        methods {
            inst fn Add(item: T) -> bool;
            inst fn AddIfNotPresent(value: T) -> bool;
            inst fn AddOrGetLocation(value: T, location: __il::ByRefMut<i32>) -> bool;
            inst fn AddValue(index: i32, hashCode: i32, value: T);
            static fn AreEqualityComparersEqual(set1: __il::Gc<crate::System::Collections::Generic::HashSet_1<T>>, set2: __il::Gc<crate::System::Collections::Generic::HashSet_1<T>>) -> bool;
            inst fn CheckUniqueAndUnfoundElements(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, returnIfUnfound: bool) -> crate::System::Collections::Generic::HashSet_1_ElementCount<T>;
            inst fn Clear();
            inst fn Contains(item: T) -> bool;
            inst fn ContainsAllElements(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            inst fn CopyFrom(source: __il::Gc<crate::System::Collections::Generic::HashSet_1<T>>);
            inst fn CopyTo_Il2CppArray1(array: __il::Gc<__il::Il2CppArray<T>>) = "CopyTo";
            inst fn CopyTo_i32_0(array: __il::Gc<__il::Il2CppArray<T>>, arrayIndex: i32) = "CopyTo";
            inst fn CopyTo_i32_i32_2(array: __il::Gc<__il::Il2CppArray<T>>, arrayIndex: i32, count: i32) = "CopyTo";
            inst fn ExceptWith(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            inst fn GetEnumerator() -> crate::System::Collections::Generic::HashSet_1_Enumerator<T>;
            virtual(27) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn IncreaseCapacity();
            inst fn Initialize(capacity: i32) -> i32;
            inst fn InternalGetHashCode(item: T) -> i32;
            inst fn InternalIndexOf(item: T) -> i32;
            inst fn IntersectWith(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            inst fn IntersectWithEnumerable(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            inst fn IntersectWithHashSetWithSameEC(other: __il::Gc<crate::System::Collections::Generic::HashSet_1<T>>);
            inst fn IsProperSubsetOf(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            inst fn IsProperSupersetOf(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            inst fn IsSubsetOf(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            inst fn IsSubsetOfHashSetWithSameEC(other: __il::Gc<crate::System::Collections::Generic::HashSet_1<T>>) -> bool;
            inst fn IsSupersetOf(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            ctor fn New_0();
            ctor fn New_IEnumerable_1_3(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            ctor fn New_IEnumerable_1_IEqualityComparer_1_4(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<T>>);
            ctor fn New_IEqualityComparer_1_1(comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<T>>);
            ctor fn New_SerializationInfo_StreamingContext5(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_i32_2(capacity: i32);
            ctor fn New_i32_IEqualityComparer_1_6(capacity: i32, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<T>>);
            virtual(28) fn OnDeserialization(sender: __il::Gc<__il::Il2CppObject>);
            inst fn Overlaps(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            inst fn Remove(item: T) -> bool;
            inst fn RemoveWhere(_cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> i32;
            inst fn SetCapacity(newSize: i32);
            inst fn SetEquals(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            inst fn SymmetricExceptWith(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            inst fn SymmetricExceptWithEnumerable(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            inst fn SymmetricExceptWithUniqueHashSet(other: __il::Gc<crate::System::Collections::Generic::HashSet_1<T>>);
            inst fn System_Collections_Generic_ICollection_T__Add(item: T) = "System.Collections.Generic.ICollection<T>.Add";
            inst fn System_Collections_Generic_ICollection_T__get_IsReadOnly() -> bool = "System.Collections.Generic.ICollection<T>.get_IsReadOnly";
            inst fn System_Collections_Generic_IEnumerable_T__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>> = "System.Collections.Generic.IEnumerable<T>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn TrimExcess();
            inst fn UnionWith(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IEnumerable_1_3(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) = ".ctor";
            inst fn _ctor_IEnumerable_1_IEqualityComparer_1_4(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<T>>) = ".ctor";
            inst fn _ctor_IEqualityComparer_1_1(comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<T>>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext5(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_i32_2(capacity: i32) = ".ctor";
            inst fn _ctor_i32_IEqualityComparer_1_6(capacity: i32, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<T>>) = ".ctor";
            inst fn get_Comparer() -> __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<T>>;
            inst fn get_Count() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+HashSet_1+ElementCount")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "HashSet`1/ElementCount", feature = "System+Collections+Generic+HashSet_1+ElementCount")]
    struct HashSet_1_ElementCount<T> {
        fields {
            pub uniqueCount: i32,
            pub unfoundCount: i32,
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+HashSet_1+Enumerator")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "HashSet`1/Enumerator", feature = "System+Collections+Generic+HashSet_1+Enumerator")]
    struct HashSet_1_Enumerator<T> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<T>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _set: __il::Gc<crate::System::Collections::Generic::HashSet_1<T>>,
            pub _index: i32,
            pub _version: i32,
            pub _current: T,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(set: __il::Gc<crate::System::Collections::Generic::HashSet_1<T>>) = ".ctor";
            inst fn get_Current() -> T;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+HashSet_1+Slot")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "HashSet`1/Slot", feature = "System+Collections+Generic+HashSet_1+Slot")]
    struct HashSet_1_Slot<T> {
        fields {
            pub hashCode: i32,
            pub next: i32,
            pub value: T,
        }
    }
}
