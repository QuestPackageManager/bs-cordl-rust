use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+ByRefParameterExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "ByRefParameterExpression", feature = "System+Linq+Expressions+ByRefParameterExpression")]
    class ByRefParameterExpression: crate::System::Linq::Expressions::TypedParameterExpression {
        methods {
            virtual(10) fn GetIsByRef() -> bool;
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
