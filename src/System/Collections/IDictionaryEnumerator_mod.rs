use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+IDictionaryEnumerator")]
cordl_type! {
    #[il2cpp("System.Collections", "IDictionaryEnumerator", feature = "System+Collections+IDictionaryEnumerator")]
    interface IDictionaryEnumerator, contract = IDictionaryEnumerator_Methods {
        implements {
            crate::System::Collections::IEnumerator,
        }
        methods {
            virtual(2) fn get_Entry() -> crate::System::Collections::DictionaryEntry;
            virtual(0) fn get_Key() -> __il::Gc<__il::Il2CppObject>;
            virtual(1) fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
