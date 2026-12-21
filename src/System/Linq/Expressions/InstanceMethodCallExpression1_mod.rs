use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+InstanceMethodCallExpression1")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "InstanceMethodCallExpression1", feature = "System+Linq+Expressions+InstanceMethodCallExpression1")]
    class InstanceMethodCallExpression1: crate::System::Linq::Expressions::InstanceMethodCallExpression {
        implements {
            crate::System::Linq::Expressions::IArgumentProvider,
        }
        fields {
            pub _arg0: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(14) fn GetArgument(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            ctor fn New(method: __il::Gc<crate::System::Reflection::MethodInfo>, instance: __il::Gc<crate::System::Linq::Expressions::Expression>, arg0: __il::Gc<crate::System::Linq::Expressions::Expression>);
            virtual(13) fn Rewrite(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, args: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::MethodCallExpression>;
            inst fn _ctor(method: __il::Gc<crate::System::Reflection::MethodInfo>, instance: __il::Gc<crate::System::Linq::Expressions::Expression>, arg0: __il::Gc<crate::System::Linq::Expressions::Expression>) = ".ctor";
            virtual(15) fn get_ArgumentCount() -> i32;
        }
    }
}
