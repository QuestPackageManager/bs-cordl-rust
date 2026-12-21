use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Collections+LinkedDictionaryEnumerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Collections", "LinkedDictionaryEnumerator", feature = "Org+BouncyCastle+Utilities+Collections+LinkedDictionaryEnumerator")]
    class LinkedDictionaryEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IDictionaryEnumerator,
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub parent: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::LinkedDictionary>,
            pub pos: i32,
        }
        methods {
            virtual(13) fn MoveNext() -> bool;
            ctor fn New(parent: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::LinkedDictionary>);
            virtual(14) fn Reset();
            inst fn _ctor(parent: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::LinkedDictionary>) = ".ctor";
            virtual(10) fn get_Current() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_CurrentKey() -> __il::Gc<__il::Il2CppObject>;
            virtual(11) fn get_Entry() -> crate::System::Collections::DictionaryEntry;
            virtual(12) fn get_Key() -> __il::Gc<__il::Il2CppObject>;
            virtual(15) fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
