use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ValueTuple")]
cordl_type! {
    #[il2cpp("System", "ValueTuple", feature = "System+ValueTuple")]
    struct ValueTuple, default = zeroed {
        implements {
            crate::System::Collections::IStructuralComparable,
            crate::System::Collections::IStructuralEquatable,
            crate::System::IComparable,
            crate::System::IComparable_1<crate::System::ValueTuple>,
            crate::System::IEquatable_1<crate::System::ValueTuple>,
            crate::System::IValueTupleInternal,
            crate::System::Runtime::CompilerServices::ITuple,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            static fn CombineHashCodes_i32_1(h1: i32, h2: i32, h3: i32) -> i32 = "CombineHashCodes";
            static fn CombineHashCodes_i32_i32_0(h1: i32, h2: i32) -> i32 = "CombineHashCodes";
            static fn CombineHashCodes_i32_i32_2(h1: i32, h2: i32, h3: i32, h4: i32) -> i32 = "CombineHashCodes";
            static fn CombineHashCodes_i32_i32_i32_3(h1: i32, h2: i32, h3: i32, h4: i32, h5: i32) -> i32 = "CombineHashCodes";
            static fn CombineHashCodes_i32_i32_i32_i32_4(h1: i32, h2: i32, h3: i32, h4: i32, h5: i32, h6: i32) -> i32 = "CombineHashCodes";
            static fn CombineHashCodes_i32_i32_i32_i32_i32_5(h1: i32, h2: i32, h3: i32, h4: i32, h5: i32, h6: i32, h7: i32) -> i32 = "CombineHashCodes";
            static fn CombineHashCodes_i32_i32_i32_i32_i32_i32_6(h1: i32, h2: i32, h3: i32, h4: i32, h5: i32, h6: i32, h7: i32, h8: i32) -> i32 = "CombineHashCodes";
            inst fn CompareTo(other: crate::System::ValueTuple) -> i32;
            static fn Create<T1, T2>(item1: T1, item2: T2) -> crate::System::ValueTuple_2<T1, T2>;
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_ValueTuple1(other: crate::System::ValueTuple) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn System_Collections_IStructuralComparable_CompareTo(other: __il::Gc<__il::Il2CppObject>, comparer: __il::Gc<crate::System::Collections::IComparer>) -> i32 = "System.Collections.IStructuralComparable.CompareTo";
            inst fn System_Collections_IStructuralEquatable_Equals(other: __il::Gc<__il::Il2CppObject>, comparer: __il::Gc<crate::System::Collections::IEqualityComparer>) -> bool = "System.Collections.IStructuralEquatable.Equals";
            inst fn System_Collections_IStructuralEquatable_GetHashCode(comparer: __il::Gc<crate::System::Collections::IEqualityComparer>) -> i32 = "System.Collections.IStructuralEquatable.GetHashCode";
            inst fn System_IComparable_CompareTo(other: __il::Gc<__il::Il2CppObject>) -> i32 = "System.IComparable.CompareTo";
            inst fn System_IValueTupleInternal_GetHashCode(comparer: __il::Gc<crate::System::Collections::IEqualityComparer>) -> i32 = "System.IValueTupleInternal.GetHashCode";
            inst fn System_IValueTupleInternal_ToStringEnd() -> __il::Gc<__il::Il2CppString> = "System.IValueTupleInternal.ToStringEnd";
            inst fn System_Runtime_CompilerServices_ITuple_get_Length() -> i32 = "System.Runtime.CompilerServices.ITuple.get_Length";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
