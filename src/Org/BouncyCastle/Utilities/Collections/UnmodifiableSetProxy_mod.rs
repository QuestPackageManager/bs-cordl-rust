use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Collections+UnmodifiableSetProxy")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Collections", "UnmodifiableSetProxy", feature = "Org+BouncyCastle+Utilities+Collections+UnmodifiableSetProxy")]
    class UnmodifiableSetProxy: crate::Org::BouncyCastle::Utilities::Collections::UnmodifiableSet {
        fields {
            pub s: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
        }
        methods {
            virtual(21) fn Contains(o: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(22) fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            virtual(24) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New(s: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>);
            inst fn _ctor(s: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>) = ".ctor";
            virtual(23) fn get_Count() -> i32;
            virtual(25) fn get_IsEmpty() -> bool;
            virtual(26) fn get_IsFixedSize() -> bool;
            virtual(28) fn get_IsSynchronized() -> bool;
            virtual(29) fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
