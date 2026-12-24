use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+CreateInstanceBinder")]
cordl_type! {
    #[il2cpp("System.Dynamic", "CreateInstanceBinder", feature = "System+Dynamic+CreateInstanceBinder")]
    class CreateInstanceBinder: crate::System::Dynamic::DynamicMetaObjectBinder, contract = CreateInstanceBinder_Methods {
        methods {
            inst fn Bind(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            abstract(9) fn FallbackCreateInstance_DynamicMetaObject1(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>, errorSuggestion: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "FallbackCreateInstance";
            inst fn FallbackCreateInstance_DynamicMetaObject_Il2CppArray0(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "FallbackCreateInstance";
        }
    }
}
