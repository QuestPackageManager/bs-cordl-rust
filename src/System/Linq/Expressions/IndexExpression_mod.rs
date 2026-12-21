use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+IndexExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "IndexExpression", feature = "System+Linq+Expressions+IndexExpression")]
    class IndexExpression: crate::System::Linq::Expressions::Expression {
        implements {
            crate::System::Linq::Expressions::IArgumentProvider,
        }
        fields {
            pub _arguments: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>,
            pub _Object_k__BackingField: __il::Gc<crate::System::Linq::Expressions::Expression>,
            pub _Indexer_k__BackingField: __il::Gc<crate::System::Reflection::PropertyInfo>,
        }
        methods {
            virtual(9) fn Accept(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn GetArgument(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            ctor fn New(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, indexer: __il::Gc<crate::System::Reflection::PropertyInfo>, arguments: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>);
            inst fn Rewrite(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, arguments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn _ctor(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, indexer: __il::Gc<crate::System::Reflection::PropertyInfo>, arguments: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) = ".ctor";
            inst fn get_ArgumentCount() -> i32;
            inst fn get_Indexer() -> __il::Gc<crate::System::Reflection::PropertyInfo>;
            inst fn get_NodeType() -> crate::System::Linq::Expressions::ExpressionType;
            inst fn get_Object() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
