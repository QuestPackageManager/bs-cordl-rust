use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+UnaryOperationBinder")]
cordl_type! {
    #[il2cpp("System.Dynamic", "UnaryOperationBinder", feature = "System+Dynamic+UnaryOperationBinder")]
    class UnaryOperationBinder: crate::System::Dynamic::DynamicMetaObjectBinder, contract = UnaryOperationBinder_Methods {
        methods {
            inst fn Bind(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            inst fn FallbackUnaryOperation_DynamicMetaObject0(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "FallbackUnaryOperation";
            abstract(9) fn FallbackUnaryOperation_DynamicMetaObject1(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, errorSuggestion: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "FallbackUnaryOperation";
        }
    }
}
