use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+TypedParameterExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "TypedParameterExpression", feature = "System+Linq+Expressions+TypedParameterExpression")]
    class TypedParameterExpression: crate::System::Linq::Expressions::ParameterExpression {
        fields {
            pub _Type_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
