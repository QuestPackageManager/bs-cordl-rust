use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+InternalDataCollectionBase")]
cordl_type! {
    #[il2cpp("System.Data", "InternalDataCollectionBase", feature = "System+Data+InternalDataCollectionBase")]
    class InternalDataCollectionBase: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(10) fn CopyTo(ar: __il::Gc<crate::System::Array>, index: i32);
            virtual(11) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn NamesEqual(s1: __il::Gc<__il::Il2CppString>, s2: __il::Gc<__il::Il2CppString>, fCaseSensitive: bool, locale: __il::Gc<crate::System::Globalization::CultureInfo>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(9) fn get_Count() -> i32;
            inst fn get_IsSynchronized() -> bool;
            virtual(12) fn get_List() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
