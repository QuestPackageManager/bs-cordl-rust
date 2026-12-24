use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+GetIndexBinder")]
cordl_type! {
    #[il2cpp("System.Dynamic", "GetIndexBinder", feature = "System+Dynamic+GetIndexBinder")]
    class GetIndexBinder: crate::System::Dynamic::DynamicMetaObjectBinder, contract = GetIndexBinder_Methods {
        methods {
            inst fn Bind(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            abstract(9) fn FallbackGetIndex_DynamicMetaObject1(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, indexes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>, errorSuggestion: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "FallbackGetIndex";
            inst fn FallbackGetIndex_DynamicMetaObject_Il2CppArray0(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, indexes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "FallbackGetIndex";
        }
    }
}
