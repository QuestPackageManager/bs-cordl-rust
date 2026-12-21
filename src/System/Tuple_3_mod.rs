use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Tuple_3")]
cordl_type! {
    #[il2cpp("System", "Tuple`3", feature = "System+Tuple_3")]
    class Tuple_3<T1, T2, T3>: __il::Il2CppObject {
        implements {
            crate::System::Collections::IStructuralComparable,
            crate::System::Collections::IStructuralEquatable,
            crate::System::IComparable,
            crate::System::ITupleInternal,
            crate::System::Runtime::CompilerServices::ITuple,
        }
        fields {
            pub m_Item1: T1,
            pub m_Item2: T2,
            pub m_Item3: T3,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(item1: T1, item2: T2, item3: T3);
            inst fn System_Collections_IStructuralComparable_CompareTo(other: __il::Gc<__il::Il2CppObject>, comparer: __il::Gc<crate::System::Collections::IComparer>) -> i32 = "System.Collections.IStructuralComparable.CompareTo";
            inst fn System_Collections_IStructuralEquatable_Equals(other: __il::Gc<__il::Il2CppObject>, comparer: __il::Gc<crate::System::Collections::IEqualityComparer>) -> bool = "System.Collections.IStructuralEquatable.Equals";
            inst fn System_Collections_IStructuralEquatable_GetHashCode(comparer: __il::Gc<crate::System::Collections::IEqualityComparer>) -> i32 = "System.Collections.IStructuralEquatable.GetHashCode";
            inst fn System_IComparable_CompareTo(obj: __il::Gc<__il::Il2CppObject>) -> i32 = "System.IComparable.CompareTo";
            inst fn System_ITupleInternal_ToString(sb: __il::Gc<crate::System::Text::StringBuilder>) -> __il::Gc<__il::Il2CppString> = "System.ITupleInternal.ToString";
            inst fn System_Runtime_CompilerServices_ITuple_get_Length() -> i32 = "System.Runtime.CompilerServices.ITuple.get_Length";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(item1: T1, item2: T2, item3: T3) = ".ctor";
            inst fn get_Item1() -> T1;
            inst fn get_Item2() -> T2;
            inst fn get_Item3() -> T3;
        }
    }
}
