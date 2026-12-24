use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+SetIndexBinder")]
cordl_type! {
    #[il2cpp("System.Dynamic", "SetIndexBinder", feature = "System+Dynamic+SetIndexBinder")]
    class SetIndexBinder: crate::System::Dynamic::DynamicMetaObjectBinder, contract = SetIndexBinder_Methods {
        methods {
            inst fn Bind(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            abstract(9) fn FallbackSetIndex_DynamicMetaObject1(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, indexes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>, value: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, errorSuggestion: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "FallbackSetIndex";
            inst fn FallbackSetIndex_DynamicMetaObject_Il2CppArray_DynamicMetaObject0(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, indexes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>, value: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "FallbackSetIndex";
        }
    }
}
