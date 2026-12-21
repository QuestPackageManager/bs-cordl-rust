use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ValueTuple_3")]
cordl_type! {
    #[il2cpp("System", "ValueTuple`3", feature = "System+ValueTuple_3")]
    struct ValueTuple_3<T1, T2, T3> {
        implements {
            crate::System::Collections::IStructuralComparable,
            crate::System::Collections::IStructuralEquatable,
            crate::System::IComparable,
            crate::System::IComparable_1<crate::System::ValueTuple_3<T1, T2, T3>>,
            crate::System::IEquatable_1<crate::System::ValueTuple_3<T1, T2, T3>>,
            crate::System::IValueTupleInternal,
            crate::System::Runtime::CompilerServices::ITuple,
        }
        fields {
            pub Item1: T1,
            pub Item2: T2,
            pub Item3: T3,
        }
        methods {
            inst fn CompareTo(other: crate::System::ValueTuple_3<T1, T2, T3>) -> i32;
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_ValueTuple_3_1(other: crate::System::ValueTuple_3<T1, T2, T3>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetHashCodeCore(comparer: __il::Gc<crate::System::Collections::IEqualityComparer>) -> i32;
            inst fn System_Collections_IStructuralComparable_CompareTo(other: __il::Gc<__il::Il2CppObject>, comparer: __il::Gc<crate::System::Collections::IComparer>) -> i32 = "System.Collections.IStructuralComparable.CompareTo";
            inst fn System_Collections_IStructuralEquatable_Equals(other: __il::Gc<__il::Il2CppObject>, comparer: __il::Gc<crate::System::Collections::IEqualityComparer>) -> bool = "System.Collections.IStructuralEquatable.Equals";
            inst fn System_Collections_IStructuralEquatable_GetHashCode(comparer: __il::Gc<crate::System::Collections::IEqualityComparer>) -> i32 = "System.Collections.IStructuralEquatable.GetHashCode";
            inst fn System_IComparable_CompareTo(other: __il::Gc<__il::Il2CppObject>) -> i32 = "System.IComparable.CompareTo";
            inst fn System_IValueTupleInternal_GetHashCode(comparer: __il::Gc<crate::System::Collections::IEqualityComparer>) -> i32 = "System.IValueTupleInternal.GetHashCode";
            inst fn System_IValueTupleInternal_ToStringEnd() -> __il::Gc<__il::Il2CppString> = "System.IValueTupleInternal.ToStringEnd";
            inst fn System_Runtime_CompilerServices_ITuple_get_Length() -> i32 = "System.Runtime.CompilerServices.ITuple.get_Length";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(item1: T1, item2: T2, item3: T3) = ".ctor";
        }
    }
}
