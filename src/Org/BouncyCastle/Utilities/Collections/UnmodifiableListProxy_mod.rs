use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Collections+UnmodifiableListProxy")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Collections", "UnmodifiableListProxy", feature = "Org+BouncyCastle+Utilities+Collections+UnmodifiableListProxy")]
    class UnmodifiableListProxy: crate::Org::BouncyCastle::Utilities::Collections::UnmodifiableList {
        fields {
            pub l: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            virtual(22) fn Contains(o: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(23) fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            virtual(25) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(36) fn GetValue(i: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(26) fn IndexOf(o: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New(l: __il::Gc<crate::System::Collections::IList>);
            inst fn _ctor(l: __il::Gc<crate::System::Collections::IList>) = ".ctor";
            virtual(24) fn get_Count() -> i32;
            virtual(28) fn get_IsFixedSize() -> bool;
            virtual(30) fn get_IsSynchronized() -> bool;
            virtual(33) fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
