use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+ICollection")]
cordl_type! {
    #[il2cpp("System.Collections", "ICollection", feature = "System+Collections+ICollection")]
    interface ICollection, contract = ICollection_Methods {
        implements {
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(0) fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            virtual(1) fn get_Count() -> i32;
            virtual(3) fn get_IsSynchronized() -> bool;
            virtual(2) fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
