use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+InvocationExpression1")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "InvocationExpression1", feature = "System+Linq+Expressions+InvocationExpression1")]
    class InvocationExpression1: crate::System::Linq::Expressions::InvocationExpression {
        fields {
            pub _arg0: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(12) fn GetArgument(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            ctor fn New(lambda: __il::Gc<crate::System::Linq::Expressions::Expression>, returnType: __il::Gc<crate::System::Type>, arg0: __il::Gc<crate::System::Linq::Expressions::Expression>);
            virtual(14) fn Rewrite(lambda: __il::Gc<crate::System::Linq::Expressions::Expression>, arguments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::InvocationExpression>;
            inst fn _ctor(lambda: __il::Gc<crate::System::Linq::Expressions::Expression>, returnType: __il::Gc<crate::System::Type>, arg0: __il::Gc<crate::System::Linq::Expressions::Expression>) = ".ctor";
            virtual(13) fn get_ArgumentCount() -> i32;
        }
    }
}
