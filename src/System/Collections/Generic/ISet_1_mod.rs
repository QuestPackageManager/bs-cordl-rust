use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+ISet_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "ISet`1", feature = "System+Collections+Generic+ISet_1")]
    interface ISet_1<T>, contract = ISet_1_Methods {
        implements {
            crate::System::Collections::Generic::ICollection_1<T>,
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(0) fn Add(item: T) -> bool;
            virtual(3) fn ExceptWith(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            virtual(2) fn IntersectWith(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            virtual(8) fn IsProperSubsetOf(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            virtual(7) fn IsProperSupersetOf(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            virtual(5) fn IsSubsetOf(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            virtual(6) fn IsSupersetOf(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            virtual(9) fn Overlaps(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            virtual(10) fn SetEquals(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            virtual(4) fn SymmetricExceptWith(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            virtual(1) fn UnionWith(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
        }
    }
}
