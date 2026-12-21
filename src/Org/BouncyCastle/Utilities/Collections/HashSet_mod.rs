use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Collections+HashSet")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Collections", "HashSet", feature = "Org+BouncyCastle+Utilities+Collections+HashSet")]
    class HashSet: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Utilities::Collections::ISet,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _cordl_impl: __il::Gc<crate::System::Collections::IDictionary>,
        }
        methods {
            virtual(18) fn Add(o: __il::Gc<__il::Il2CppObject>);
            virtual(19) fn AddAll(e: __il::Gc<crate::System::Collections::IEnumerable>);
            virtual(20) fn Clear();
            virtual(21) fn Contains(o: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(22) fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            virtual(24) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New_0();
            ctor fn New_IEnumerable1(s: __il::Gc<crate::System::Collections::IEnumerable>);
            virtual(29) fn Remove(o: __il::Gc<__il::Il2CppObject>);
            virtual(30) fn RemoveAll(e: __il::Gc<crate::System::Collections::IEnumerable>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IEnumerable1(s: __il::Gc<crate::System::Collections::IEnumerable>) = ".ctor";
            virtual(23) fn get_Count() -> i32;
            virtual(25) fn get_IsEmpty() -> bool;
            virtual(26) fn get_IsFixedSize() -> bool;
            virtual(27) fn get_IsReadOnly() -> bool;
            virtual(28) fn get_IsSynchronized() -> bool;
            virtual(31) fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
