use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Collections+UnmodifiableDictionaryProxy")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Collections", "UnmodifiableDictionaryProxy", feature = "Org+BouncyCastle+Utilities+Collections+UnmodifiableDictionaryProxy")]
    class UnmodifiableDictionaryProxy: crate::Org::BouncyCastle::Utilities::Collections::UnmodifiableDictionary {
        fields {
            pub d: __il::Gc<crate::System::Collections::IDictionary>,
        }
        methods {
            virtual(22) fn Contains(k: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(23) fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            virtual(25) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IDictionaryEnumerator>;
            virtual(35) fn GetValue(k: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(d: __il::Gc<crate::System::Collections::IDictionary>);
            inst fn _ctor(d: __il::Gc<crate::System::Collections::IDictionary>) = ".ctor";
            virtual(24) fn get_Count() -> i32;
            virtual(27) fn get_IsFixedSize() -> bool;
            virtual(29) fn get_IsSynchronized() -> bool;
            virtual(31) fn get_Keys() -> __il::Gc<crate::System::Collections::ICollection>;
            virtual(30) fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
            virtual(32) fn get_Values() -> __il::Gc<crate::System::Collections::ICollection>;
        }
    }
}
