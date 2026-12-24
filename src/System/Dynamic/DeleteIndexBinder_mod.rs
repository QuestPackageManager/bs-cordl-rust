use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+DeleteIndexBinder")]
cordl_type! {
    #[il2cpp("System.Dynamic", "DeleteIndexBinder", feature = "System+Dynamic+DeleteIndexBinder")]
    class DeleteIndexBinder: crate::System::Dynamic::DynamicMetaObjectBinder, contract = DeleteIndexBinder_Methods {
        methods {
            inst fn Bind(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            abstract(9) fn FallbackDeleteIndex_DynamicMetaObject1(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, indexes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>, errorSuggestion: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "FallbackDeleteIndex";
            inst fn FallbackDeleteIndex_DynamicMetaObject_Il2CppArray0(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, indexes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "FallbackDeleteIndex";
        }
    }
}
