use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Block5")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Block5", feature = "System+Linq+Expressions+Block5")]
    class Block5: crate::System::Linq::Expressions::BlockExpression {
        fields {
            pub _arg0: __il::Gc<__il::Il2CppObject>,
            pub _arg1: __il::Gc<crate::System::Linq::Expressions::Expression>,
            pub _arg2: __il::Gc<crate::System::Linq::Expressions::Expression>,
            pub _arg3: __il::Gc<crate::System::Linq::Expressions::Expression>,
            pub _arg4: __il::Gc<crate::System::Linq::Expressions::Expression>,
        }
        methods {
            virtual(10) fn GetExpression(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(12) fn GetOrMakeExpressions() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>;
            ctor fn New(arg0: __il::Gc<crate::System::Linq::Expressions::Expression>, arg1: __il::Gc<crate::System::Linq::Expressions::Expression>, arg2: __il::Gc<crate::System::Linq::Expressions::Expression>, arg3: __il::Gc<crate::System::Linq::Expressions::Expression>, arg4: __il::Gc<crate::System::Linq::Expressions::Expression>);
            virtual(14) fn Rewrite(variables: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::BlockExpression>;
            inst fn _ctor(arg0: __il::Gc<crate::System::Linq::Expressions::Expression>, arg1: __il::Gc<crate::System::Linq::Expressions::Expression>, arg2: __il::Gc<crate::System::Linq::Expressions::Expression>, arg3: __il::Gc<crate::System::Linq::Expressions::Expression>, arg4: __il::Gc<crate::System::Linq::Expressions::Expression>) = ".ctor";
            virtual(11) fn get_ExpressionCount() -> i32;
        }
    }
}
