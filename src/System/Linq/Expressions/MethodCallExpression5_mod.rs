use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+MethodCallExpression5")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "MethodCallExpression5", feature = "System+Linq+Expressions+MethodCallExpression5")]
    class MethodCallExpression5: crate::System::Linq::Expressions::MethodCallExpression {
        implements {
            crate::System::Linq::Expressions::IArgumentProvider,
        }
        fields {
            pub _arg0: __il::Gc<__il::Il2CppObject>,
            pub _arg1: __il::Gc<crate::System::Linq::Expressions::Expression>,
            pub _arg2: __il::Gc<crate::System::Linq::Expressions::Expression>,
            pub _arg3: __il::Gc<crate::System::Linq::Expressions::Expression>,
            pub _arg4: __il::Gc<crate::System::Linq::Expressions::Expression>,
        }
        methods {
            virtual(14) fn GetArgument(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            ctor fn New(method: __il::Gc<crate::System::Reflection::MethodInfo>, arg0: __il::Gc<crate::System::Linq::Expressions::Expression>, arg1: __il::Gc<crate::System::Linq::Expressions::Expression>, arg2: __il::Gc<crate::System::Linq::Expressions::Expression>, arg3: __il::Gc<crate::System::Linq::Expressions::Expression>, arg4: __il::Gc<crate::System::Linq::Expressions::Expression>);
            virtual(13) fn Rewrite(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, args: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::MethodCallExpression>;
            inst fn _ctor(method: __il::Gc<crate::System::Reflection::MethodInfo>, arg0: __il::Gc<crate::System::Linq::Expressions::Expression>, arg1: __il::Gc<crate::System::Linq::Expressions::Expression>, arg2: __il::Gc<crate::System::Linq::Expressions::Expression>, arg3: __il::Gc<crate::System::Linq::Expressions::Expression>, arg4: __il::Gc<crate::System::Linq::Expressions::Expression>) = ".ctor";
            virtual(15) fn get_ArgumentCount() -> i32;
        }
    }
}
