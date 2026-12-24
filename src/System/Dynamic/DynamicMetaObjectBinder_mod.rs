use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+DynamicMetaObjectBinder")]
cordl_type! {
    #[il2cpp("System.Dynamic", "DynamicMetaObjectBinder", feature = "System+Dynamic+DynamicMetaObjectBinder")]
    class DynamicMetaObjectBinder: crate::System::Runtime::CompilerServices::CallSiteBinder, contract = DynamicMetaObjectBinder_Methods {
        methods {
            abstract(7) fn Bind_DynamicMetaObject_Il2CppArray1(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "Bind";
            inst fn Bind_Il2CppArray_ReadOnlyCollection_1_LabelTarget0(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, parameters: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>, returnLabel: __il::Gc<crate::System::Linq::Expressions::LabelTarget>) -> __il::Gc<crate::System::Linq::Expressions::Expression> = "Bind";
            static fn CreateArgumentMetaObjects(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, parameters: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>;
            inst fn GetUpdateExpression(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_IsStandardBinder() -> bool;
            virtual(6) fn get_ReturnType() -> __il::Gc<crate::System::Type>;
        }
    }
}
