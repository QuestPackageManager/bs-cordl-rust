use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+ArrayHelpers")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "ArrayHelpers", feature = "UnityEngine+InputSystem+Utilities+ArrayHelpers")]
    class ArrayHelpers: __il::Il2CppObject {
        methods {
            static fn AppendListWithCapacity<TValue, TValues>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<TValue>>>, length: __il::ByRefMut<i32>, values: TValues, capacityIncrement: i32) -> i32;
            static fn AppendToImmutable<TValue>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<TValue>>>, values: __il::Gc<__il::Il2CppArray<TValue>>) -> i32;
            static fn AppendWithCapacity_Allocator1<TValue>(array: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<TValue>>, count: __il::ByRefMut<i32>, value: TValue, capacityIncrement: i32, allocator: crate::Unity::Collections::Allocator) -> i32 = "AppendWithCapacity";
            static fn AppendWithCapacity_ByRefMut_ByRefMut_TValue_i32_0<TValue>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<TValue>>>, count: __il::ByRefMut<i32>, value: TValue, capacityIncrement: i32) -> i32 = "AppendWithCapacity";
            static fn Append_IEnumerable_1_1<TValue>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<TValue>>>, values: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TValue>>) -> i32 = "Append";
            static fn Append_TValue0<TValue>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<TValue>>>, value: TValue) -> i32 = "Append";
            static fn Clear_ByRefMut2<TValue>(array: __il::Gc<__il::Il2CppArray<TValue>>, count: __il::ByRefMut<i32>) = "Clear";
            static fn Clear_Il2CppArray0<TValue>(array: __il::Gc<__il::Il2CppArray<TValue>>) = "Clear";
            static fn Clear_i32_1<TValue>(array: __il::Gc<__il::Il2CppArray<TValue>>, count: i32) = "Clear";
            static fn Clone<TValue>(array: __il::Gc<__il::Il2CppArray<TValue>>) -> __il::Gc<__il::Il2CppArray<TValue>>;
            static fn Contains<TValue>(array: __il::Gc<__il::Il2CppArray<TValue>>, value: TValue) -> bool;
            static fn ContainsReference_TValue0<TValue>(array: __il::Gc<__il::Il2CppArray<TValue>>, value: TValue) -> bool = "ContainsReference";
            static fn ContainsReference_i32_TSecond1<TFirst, TSecond>(array: __il::Gc<__il::Il2CppArray<TFirst>>, count: i32, value: TSecond) -> bool = "ContainsReference";
            static fn ContainsReference_i32_i32_TSecond2<TFirst, TSecond>(array: __il::Gc<__il::Il2CppArray<TFirst>>, startIndex: i32, count: i32, value: TSecond) -> bool = "ContainsReference";
            static fn Copy<TValue>(array: __il::Gc<__il::Il2CppArray<TValue>>) -> __il::Gc<__il::Il2CppArray<TValue>>;
            static fn DuplicateWithCapacity<TValue>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<TValue>>>, count: i32, capacity: i32, capacityIncrement: i32);
            static fn EnsureCapacity<TValue>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<TValue>>>, count: i32, capacity: i32, capacityIncrement: i32);
            static fn Erase<TValue>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<TValue>>>, value: TValue) -> bool;
            static fn EraseAt<TValue>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<TValue>>>, index: i32);
            static fn EraseAtByMovingTail<TValue>(array: __il::Gc<__il::Il2CppArray<TValue>>, count: __il::ByRefMut<i32>, index: i32);
            static fn EraseAtWithCapacity_Il2CppArray0<TValue>(array: __il::Gc<__il::Il2CppArray<TValue>>, count: __il::ByRefMut<i32>, index: i32) = "EraseAtWithCapacity";
            static fn EraseAtWithCapacity_NativeArray_1_1<TValue>(array: crate::Unity::Collections::NativeArray_1<TValue>, count: __il::ByRefMut<i32>, index: i32) = "EraseAtWithCapacity";
            static fn EraseSliceWithCapacity<TValue>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<TValue>>>, length: __il::ByRefMut<i32>, index: i32, count: i32);
            static fn GrowBy_Allocator1<TValue>(array: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<TValue>>, count: i32, allocator: crate::Unity::Collections::Allocator) -> i32 = "GrowBy";
            static fn GrowBy_ByRefMut_i32_0<TValue>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<TValue>>>, count: i32) -> i32 = "GrowBy";
            static fn GrowWithCapacity_Allocator1<TValue>(array: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<TValue>>, count: __il::ByRefMut<i32>, growBy: i32, capacityIncrement: i32, allocator: crate::Unity::Collections::Allocator) -> i32 = "GrowWithCapacity";
            static fn GrowWithCapacity_ByRefMut_ByRefMut_i32_i32_0<TValue>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<TValue>>>, count: __il::ByRefMut<i32>, growBy: i32, capacityIncrement: i32) -> i32 = "GrowWithCapacity";
            static fn HaveDuplicateReferences<TFirst>(first: __il::Gc<__il::Il2CppArray<TFirst>>, index: i32, count: i32) -> bool;
            static fn HaveEqualElements<TValue>(first: __il::Gc<__il::Il2CppArray<TValue>>, second: __il::Gc<__il::Il2CppArray<TValue>>, count: i32) -> bool;
            static fn IndexOfReference_Il2CppArray_TSecond_i32_0<TFirst, TSecond>(array: __il::Gc<__il::Il2CppArray<TFirst>>, value: TSecond, count: i32) -> i32 = "IndexOfReference";
            static fn IndexOfReference_i32_1<TFirst, TSecond>(array: __il::Gc<__il::Il2CppArray<TFirst>>, value: TSecond, startIndex: i32, count: i32) -> i32 = "IndexOfReference";
            static fn IndexOfValue<TValue>(array: __il::Gc<__il::Il2CppArray<TValue>>, value: TValue, startIndex: i32, count: i32) -> i32;
            static fn IndexOf_Predicate_1_1<TValue>(array: __il::Gc<__il::Il2CppArray<TValue>>, predicate: __il::Gc<crate::System::Predicate_1<TValue>>) -> i32 = "IndexOf";
            static fn IndexOf_Predicate_1_i32_i32_2<TValue>(array: __il::Gc<__il::Il2CppArray<TValue>>, predicate: __il::Gc<crate::System::Predicate_1<TValue>>, startIndex: i32, count: i32) -> i32 = "IndexOf";
            static fn IndexOf_TValue_i32_i32_0<TValue>(array: __il::Gc<__il::Il2CppArray<TValue>>, value: TValue, startIndex: i32, count: i32) -> i32 = "IndexOf";
            static fn InsertAt<TValue>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<TValue>>>, index: i32, value: TValue);
            static fn InsertAtWithCapacity<TValue>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<TValue>>>, count: __il::ByRefMut<i32>, index: i32, value: TValue, capacityIncrement: i32);
            static fn Join<TValue>(value: TValue, values: __il::Gc<__il::Il2CppArray<TValue>>) -> __il::Gc<__il::Il2CppArray<TValue>>;
            static fn LengthSafe<TValue>(array: __il::Gc<__il::Il2CppArray<TValue>>) -> i32;
            static fn Merge_IEqualityComparer_1_1<TValue>(first: __il::Gc<__il::Il2CppArray<TValue>>, second: __il::Gc<__il::Il2CppArray<TValue>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TValue>>) -> __il::Gc<__il::Il2CppArray<TValue>> = "Merge";
            static fn Merge_Il2CppArray_Il2CppArray0<TValue>(first: __il::Gc<__il::Il2CppArray<TValue>>, second: __il::Gc<__il::Il2CppArray<TValue>>) -> __il::Gc<__il::Il2CppArray<TValue>> = "Merge";
            static fn MoveSlice<TValue>(array: __il::Gc<__il::Il2CppArray<TValue>>, sourceIndex: i32, destinationIndex: i32, count: i32);
            static fn PutAtIfNotSet<TValue>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<TValue>>>, index: i32, valueFn: __il::Gc<crate::System::Func_1<TValue>>);
            static fn Resize<TValue>(array: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<TValue>>, newSize: i32, allocator: crate::Unity::Collections::Allocator);
            static fn Select<TOld, TNew>(array: __il::Gc<__il::Il2CppArray<TOld>>, converter: __il::Gc<crate::System::Func_2<TOld, TNew>>) -> __il::Gc<__il::Il2CppArray<TNew>>;
            static fn Swap<TValue>(first: __il::ByRefMut<TValue>, second: __il::ByRefMut<TValue>);
            static fn SwapElements_Il2CppArray0<TValue>(array: __il::Gc<__il::Il2CppArray<TValue>>, index1: i32, index2: i32) = "SwapElements";
            static fn SwapElements_NativeArray_1_1<TValue>(array: crate::Unity::Collections::NativeArray_1<TValue>, index1: i32, index2: i32) = "SwapElements";
        }
    }
}
