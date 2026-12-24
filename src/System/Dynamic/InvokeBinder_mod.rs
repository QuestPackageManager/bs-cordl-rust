use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+InvokeBinder")]
cordl_type! {
    #[il2cpp("System.Dynamic", "InvokeBinder", feature = "System+Dynamic+InvokeBinder")]
    class InvokeBinder: crate::System::Dynamic::DynamicMetaObjectBinder, contract = InvokeBinder_Methods {
        methods {
            inst fn Bind(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            abstract(9) fn FallbackInvoke_DynamicMetaObject1(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>, errorSuggestion: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "FallbackInvoke";
            inst fn FallbackInvoke_DynamicMetaObject_Il2CppArray0(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "FallbackInvoke";
        }
    }
}
