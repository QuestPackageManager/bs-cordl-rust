use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+Design+IDictionaryService")]
cordl_type! {
    #[il2cpp("System.ComponentModel.Design", "IDictionaryService", feature = "System+ComponentModel+Design+IDictionaryService")]
    interface IDictionaryService, contract = IDictionaryService_Methods {
        methods {
            virtual(0) fn GetValue(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(1) fn SetValue(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
