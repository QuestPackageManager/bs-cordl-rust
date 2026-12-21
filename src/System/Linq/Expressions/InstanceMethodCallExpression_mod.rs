use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+InstanceMethodCallExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "InstanceMethodCallExpression", feature = "System+Linq+Expressions+InstanceMethodCallExpression")]
    class InstanceMethodCallExpression: crate::System::Linq::Expressions::MethodCallExpression {
        implements {
            crate::System::Linq::Expressions::IArgumentProvider,
        }
        fields {
            pub _instance: __il::Gc<crate::System::Linq::Expressions::Expression>,
        }
        methods {
            virtual(12) fn GetInstance() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            ctor fn New(method: __il::Gc<crate::System::Reflection::MethodInfo>, instance: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn _ctor(method: __il::Gc<crate::System::Reflection::MethodInfo>, instance: __il::Gc<crate::System::Linq::Expressions::Expression>) = ".ctor";
        }
    }
}
