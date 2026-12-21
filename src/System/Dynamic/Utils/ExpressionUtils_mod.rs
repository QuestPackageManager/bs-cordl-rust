use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+Utils+ExpressionUtils")]
cordl_type! {
    #[il2cpp("System.Dynamic.Utils", "ExpressionUtils", feature = "System+Dynamic+Utils+ExpressionUtils")]
    class ExpressionUtils: __il::Il2CppObject {
        methods {
            static fn GetParametersForValidation(method: __il::Gc<crate::System::Reflection::MethodBase>, nodeKind: crate::System::Linq::Expressions::ExpressionType) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>;
            static fn RequiresCanRead_Expression_Il2CppString0(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, paramName: __il::Gc<__il::Il2CppString>) = "RequiresCanRead";
            static fn RequiresCanRead_i32_1(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, paramName: __il::Gc<__il::Il2CppString>, idx: i32) = "RequiresCanRead";
            static fn ReturnObject<T>(collectionOrT: __il::Gc<__il::Il2CppObject>) -> T;
            static fn ReturnReadOnly<T>(collection: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<T>>>) -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<T>>;
            static fn SameElements<T>(replacement: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>>, current: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<T>>) -> bool;
            static fn SameElementsInCollection<T>(replacement: __il::Gc<crate::System::Collections::Generic::ICollection_1<T>>, current: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<T>>) -> bool;
            static fn TryQuote(parameterType: __il::Gc<crate::System::Type>, argument: __il::ByRefMut<__il::Gc<crate::System::Linq::Expressions::Expression>>) -> bool;
            static fn ValidateArgumentCount_LambdaExpression1(lambda: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>) = "ValidateArgumentCount";
            static fn ValidateArgumentCount_MethodBase_ExpressionType_i32_Il2CppArray0(method: __il::Gc<crate::System::Reflection::MethodBase>, nodeKind: crate::System::Linq::Expressions::ExpressionType, count: i32, pis: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>) = "ValidateArgumentCount";
            static fn ValidateArgumentTypes(method: __il::Gc<crate::System::Reflection::MethodBase>, nodeKind: crate::System::Linq::Expressions::ExpressionType, arguments: __il::ByRefMut<__il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>>, methodParamName: __il::Gc<__il::Il2CppString>);
            static fn ValidateOneArgument(method: __il::Gc<crate::System::Reflection::MethodBase>, nodeKind: crate::System::Linq::Expressions::ExpressionType, arguments: __il::Gc<crate::System::Linq::Expressions::Expression>, pi: __il::Gc<crate::System::Reflection::ParameterInfo>, methodParamName: __il::Gc<__il::Il2CppString>, argumentParamName: __il::Gc<__il::Il2CppString>, index: i32) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
        }
    }
}
