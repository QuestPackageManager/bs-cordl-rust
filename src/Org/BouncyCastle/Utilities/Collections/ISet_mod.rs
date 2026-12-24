use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Collections+ISet")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Collections", "ISet", feature = "Org+BouncyCastle+Utilities+Collections+ISet")]
    interface ISet, contract = ISet_Methods {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(0) fn Add(o: __il::Gc<__il::Il2CppObject>);
            virtual(1) fn AddAll(e: __il::Gc<crate::System::Collections::IEnumerable>);
            virtual(2) fn Clear();
            virtual(3) fn Contains(o: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(7) fn Remove(o: __il::Gc<__il::Il2CppObject>);
            virtual(8) fn RemoveAll(e: __il::Gc<crate::System::Collections::IEnumerable>);
            virtual(4) fn get_IsEmpty() -> bool;
            virtual(5) fn get_IsFixedSize() -> bool;
            virtual(6) fn get_IsReadOnly() -> bool;
        }
    }
}
