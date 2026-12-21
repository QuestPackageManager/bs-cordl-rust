use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+TypedConstantExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "TypedConstantExpression", feature = "System+Linq+Expressions+TypedConstantExpression")]
    class TypedConstantExpression: crate::System::Linq::Expressions::ConstantExpression {
        fields {
            pub _Type_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(value: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor(value: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
