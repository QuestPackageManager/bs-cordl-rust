use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+BinaryOperationBinder")]
cordl_type! {
    #[il2cpp("System.Dynamic", "BinaryOperationBinder", feature = "System+Dynamic+BinaryOperationBinder")]
    class BinaryOperationBinder: crate::System::Dynamic::DynamicMetaObjectBinder, contract = BinaryOperationBinder_Methods {
        fields {
            pub _Operation_k__BackingField: crate::System::Linq::Expressions::ExpressionType,
        }
        methods {
            inst fn Bind(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            abstract(9) fn FallbackBinaryOperation_DynamicMetaObject1(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, arg: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, errorSuggestion: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "FallbackBinaryOperation";
            inst fn FallbackBinaryOperation_DynamicMetaObject_DynamicMetaObject0(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, arg: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "FallbackBinaryOperation";
            inst fn get_Operation() -> crate::System::Linq::Expressions::ExpressionType;
        }
    }
}
